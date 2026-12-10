#include "fixed_camera.h"

#include "paths.h"
#include "permission.h"

#include <QDateTime>
#include <QDir>
#include <QVideoFrame>
#include <algorithm>
#include <array>
#include <cmath>
#include <functional>
#include <mutex>

#ifdef Q_OS_ANDROID
#include <QJniObject>
#include <camera/NdkCameraCaptureSession.h>
#include <camera/NdkCameraDevice.h>
#include <camera/NdkCameraManager.h>
#include <camera/NdkCameraMetadata.h>
#include <media/NdkImageReader.h>
#endif

namespace {

constexpr auto kKeyDenied = "ui.error.camera_denied";
constexpr auto kKeyFailed = "ui.error.camera_failed";
constexpr auto kKeyFixed = "ui.error.camera_fixed";

constexpr int kWidth = 640;
constexpr int kHeight = 480;
constexpr int kColumns = 32;
constexpr int kRows = 24;
constexpr int kParts = 3;                   // Y, Cb, Cr

constexpr int kSettleFrames = 20;           // the automatic exposure needs about that long
constexpr int kSettleMax = 75;              // it never says it is settled: go on
constexpr int kAimFrames = 3;
constexpr int kAimTries = 6;
constexpr int kCheckFrames = 6;
constexpr int kMissedMax = 90;              // the exposure asked for never came
constexpr int kFrameMs = 200;
constexpr size_t kKept = 12;                // pictures waiting for their exposure

// The bright part of the picture goes here, of 255: room for the grey card and a hot spot, about a
// stop and a half, and enough light in the dark corners.
constexpr double kPeak = 80;
constexpr double kPeakPart = 0.9;           // not the brightest: a lamp in the picture is no wall
constexpr double kClipped = 240;
constexpr double kNearEnough = 0.4;         // stops
constexpr double kSameLight = 0.06;         // stops; the sensor rounds its gain
// Whole half-waves of mains light (50 Hz), so lamps do not flicker through the picture.
constexpr std::array kTimesMs = {40.0, 20.0, 10.0};

double stops(double a, double b)
{
    return std::log2(a / b);
}

// The picture is linear; screens are not. A table, as it runs for every pixel.
const std::array<uchar, 256> &screenCurve()
{
    static const auto table = [] {
        std::array<uchar, 256> t{};
        for (int i = 0; i < 256; ++i) {
            t[i] = uchar(std::lround(255 * std::pow(i / 255.0, 1 / 2.2)));
        }
        return t;
    }();
    return table;
}

} // namespace

#ifdef Q_OS_ANDROID

// The system's camera: one request that repeats, each picture as a grid and an image. Its callbacks
// come on threads of the system and go to the Qt thread at once.
class FixedCamera::Device
{
public:
    using OnPicture = std::function<void(qint64, Picture)>;
    using OnExposure = std::function<void(qint64, Exposure)>;
    using OnLost = std::function<void()>;

    ~Device()
    {
        if (m_session) {
            ACameraCaptureSession_stopRepeating(m_session);
            ACameraCaptureSession_close(m_session);
        }
        if (m_device) {
            ACameraDevice_close(m_device);
        }
        // AImageReader_delete waits for a picture being read while holding the lock that reading
        // needs: without this both would wait forever. Once the lock is free no picture is read,
        // and a later one sees `m_closing`.
        {
            const std::lock_guard lock(m_reading);
            m_closing = true;
        }
        if (m_request) {
            ACaptureRequest_free(m_request);
        }
        if (m_target) {
            ACameraOutputTarget_free(m_target);
        }
        if (m_outputs) {
            ACaptureSessionOutputContainer_free(m_outputs);
        }
        if (m_output) {
            ACaptureSessionOutput_free(m_output);
        }
        if (m_reader) {
            AImageReader_delete(m_reader);
        }
        if (m_manager) {
            ACameraManager_delete(m_manager);
        }
    }

    // The key of the failure, null when it runs.
    const char *open(OnPicture picture, OnExposure exposure, OnLost lost)
    {
        m_onPicture = std::move(picture);
        m_onExposure = std::move(exposure);
        m_onLost = std::move(lost);
        m_manager = ACameraManager_create();

        const QByteArray id = find();
        if (id.isEmpty()) {
            return kKeyFixed;
        }
        m_deviceEvents = {this, [](void *self, ACameraDevice *) { static_cast<Device *>(self)->m_onLost(); },
                          [](void *self, ACameraDevice *, int) { static_cast<Device *>(self)->m_onLost(); }};
        if (ACameraManager_openCamera(m_manager, id.constData(), &m_deviceEvents, &m_device) != ACAMERA_OK) {
            return kKeyFailed;
        }
        return connectReader() && connectSession() && repeat() ? nullptr : kKeyFailed;
    }

    // The automatic exposure and white balance, to start from.
    bool automatic()
    {
        const uint8_t on = ACAMERA_CONTROL_AE_MODE_ON;
        const uint8_t unlocked = ACAMERA_CONTROL_AWB_LOCK_OFF;
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_CONTROL_AE_MODE, 1, &on);
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_CONTROL_AWB_LOCK, 1, &unlocked);
        return repeat();
    }

    // A fixed exposure of about `light` (ms times ISO), the white balance as it is now.
    bool fix(double light)
    {
        double ms = light / m_isoMin;
        for (const double time : kTimesMs) {
            if (light / time >= m_isoMin) {
                ms = time;
                break;
            }
        }
        const int64_t ns = std::clamp(int64_t(ms * 1e6), m_timeMin, m_timeMax);
        const int32_t iso = std::clamp(int32_t(std::lround(light / (ns / 1e6))), m_isoMin, m_isoMax);

        const uint8_t off = ACAMERA_CONTROL_AE_MODE_OFF;
        const uint8_t locked = ACAMERA_CONTROL_AWB_LOCK_ON;
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_CONTROL_AE_MODE, 1, &off);
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_CONTROL_AWB_LOCK, 1, &locked);
        ACaptureRequest_setEntry_i64(m_request, ACAMERA_SENSOR_EXPOSURE_TIME, 1, &ns);
        ACaptureRequest_setEntry_i32(m_request, ACAMERA_SENSOR_SENSITIVITY, 1, &iso);
        m_fixed = ns / 1e6 * iso;
        return repeat();
    }

    // The exposure fix() really asked for, within what the sensor can.
    double fixed() const { return m_fixed; }

private:
    // The first back camera that takes a fixed exposure and a tone curve of ours.
    QByteArray find()
    {
        ACameraIdList *ids = nullptr;
        if (ACameraManager_getCameraIdList(m_manager, &ids) != ACAMERA_OK) {
            return {};
        }
        QByteArray found;
        for (int i = 0; i < ids->numCameras && found.isEmpty(); ++i) {
            ACameraMetadata *facts = nullptr;
            if (ACameraManager_getCameraCharacteristics(m_manager, ids->cameraIds[i], &facts) != ACAMERA_OK) {
                continue;
            }
            if (fits(facts)) {
                found = ids->cameraIds[i];
            }
            ACameraMetadata_free(facts);
        }
        ACameraManager_deleteCameraIdList(ids);
        return found;
    }

    bool fits(const ACameraMetadata *facts)
    {
        const auto has = [facts](uint32_t tag, uint8_t value) {
            ACameraMetadata_const_entry e;
            if (ACameraMetadata_getConstEntry(facts, tag, &e) != ACAMERA_OK) {
                return false;
            }
            return std::find(e.data.u8, e.data.u8 + e.count, value) != e.data.u8 + e.count;
        };
        ACameraMetadata_const_entry time;
        ACameraMetadata_const_entry iso;
        const bool fit = has(ACAMERA_LENS_FACING, ACAMERA_LENS_FACING_BACK)
            && has(ACAMERA_REQUEST_AVAILABLE_CAPABILITIES, ACAMERA_REQUEST_AVAILABLE_CAPABILITIES_MANUAL_SENSOR)
            && has(ACAMERA_TONEMAP_AVAILABLE_TONE_MAP_MODES, ACAMERA_TONEMAP_MODE_CONTRAST_CURVE)
            && ACameraMetadata_getConstEntry(facts, ACAMERA_SENSOR_INFO_EXPOSURE_TIME_RANGE, &time) == ACAMERA_OK
            && ACameraMetadata_getConstEntry(facts, ACAMERA_SENSOR_INFO_SENSITIVITY_RANGE, &iso) == ACAMERA_OK;
        if (!fit) {
            return false;
        }
        m_timeMin = time.data.i64[0];
        m_timeMax = time.data.i64[1];
        m_isoMin = iso.data.i32[0];
        m_isoMax = iso.data.i32[1];
        return true;
    }

    bool connectReader()
    {
        if (AImageReader_new(kWidth, kHeight, AIMAGE_FORMAT_YUV_420_888, 3, &m_reader) != AMEDIA_OK) {
            return false;
        }
        m_imageEvents = {this, [](void *self, AImageReader *reader) { static_cast<Device *>(self)->onImage(reader); }};
        AImageReader_setImageListener(m_reader, &m_imageEvents);
        return true;
    }

    bool connectSession()
    {
        ANativeWindow *window = nullptr;
        const bool made = AImageReader_getWindow(m_reader, &window) == AMEDIA_OK
            && ACaptureSessionOutputContainer_create(&m_outputs) == ACAMERA_OK
            && ACaptureSessionOutput_create(window, &m_output) == ACAMERA_OK
            && ACaptureSessionOutputContainer_add(m_outputs, m_output) == ACAMERA_OK
            && ACameraOutputTarget_create(window, &m_target) == ACAMERA_OK
            && ACameraDevice_createCaptureRequest(m_device, TEMPLATE_PREVIEW, &m_request) == ACAMERA_OK
            && ACaptureRequest_addTarget(m_request, m_target) == ACAMERA_OK;
        if (!made) {
            return false;
        }

        // Straight from black to white: no contrast, no local brightening.
        const float line[] = {0, 0, 1, 1};
        const uint8_t curve = ACAMERA_TONEMAP_MODE_CONTRAST_CURVE;
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_TONEMAP_MODE, 1, &curve);
        for (const uint32_t channel : {ACAMERA_TONEMAP_CURVE_RED, ACAMERA_TONEMAP_CURVE_GREEN, ACAMERA_TONEMAP_CURVE_BLUE}) {
            ACaptureRequest_setEntry_float(m_request, channel, 4, line);
        }

        const auto nothing = [](void *, ACameraCaptureSession *) {};
        m_sessionEvents = {this, nothing, nothing, nothing};
        return ACameraDevice_createCaptureSession(m_device, m_outputs, &m_sessionEvents, &m_session) == ACAMERA_OK;
    }

    bool repeat()
    {
        ACameraCaptureSession_captureCallbacks events{};
        events.context = this;
        events.onCaptureCompleted = [](void *self, ACameraCaptureSession *, ACaptureRequest *, const ACameraMetadata *result) {
            static_cast<Device *>(self)->onResult(result);
        };
        return ACameraCaptureSession_setRepeatingRequest(m_session, &events, 1, &m_request, nullptr) == ACAMERA_OK;
    }

    void onResult(const ACameraMetadata *result)
    {
        ACameraMetadata_const_entry time;
        ACameraMetadata_const_entry ns;
        ACameraMetadata_const_entry iso;
        ACameraMetadata_const_entry state;
        if (ACameraMetadata_getConstEntry(result, ACAMERA_SENSOR_TIMESTAMP, &time) != ACAMERA_OK
            || ACameraMetadata_getConstEntry(result, ACAMERA_SENSOR_EXPOSURE_TIME, &ns) != ACAMERA_OK
            || ACameraMetadata_getConstEntry(result, ACAMERA_SENSOR_SENSITIVITY, &iso) != ACAMERA_OK) {
            return;
        }
        Exposure exposure{ns.data.i64[0] / 1e6, double(iso.data.i32[0]), false};
        if (ACameraMetadata_getConstEntry(result, ACAMERA_CONTROL_AE_STATE, &state) == ACAMERA_OK) {
            exposure.settled = state.data.u8[0] == ACAMERA_CONTROL_AE_STATE_CONVERGED
                || state.data.u8[0] == ACAMERA_CONTROL_AE_STATE_FLASH_REQUIRED;
        }
        m_onExposure(time.data.i64[0], exposure);
    }

    void onImage(AImageReader *reader)
    {
        const std::lock_guard lock(m_reading);
        if (m_closing) {
            return;
        }
        AImage *image = nullptr;
        if (AImageReader_acquireLatestImage(reader, &image) != AMEDIA_OK || !image) {
            return;
        }
        int64_t time = 0;
        Planes p;
        int size = 0;
        const bool whole = AImage_getTimestamp(image, &time) == AMEDIA_OK
            && AImage_getPlaneData(image, 0, &p.y, &size) == AMEDIA_OK
            && AImage_getPlaneData(image, 1, &p.u, &size) == AMEDIA_OK
            && AImage_getPlaneData(image, 2, &p.v, &size) == AMEDIA_OK
            && AImage_getPlaneRowStride(image, 0, &p.yRow) == AMEDIA_OK
            && AImage_getPlaneRowStride(image, 1, &p.uvRow) == AMEDIA_OK
            && AImage_getPlanePixelStride(image, 1, &p.uvStep) == AMEDIA_OK;
        if (whole) {
            m_onPicture(time, Picture{grid(p), picture(p)});
        }
        AImage_delete(image);
    }

    struct Planes {
        uint8_t *y = nullptr;
        uint8_t *u = nullptr;
        uint8_t *v = nullptr;
        int yRow = 0;
        int uvRow = 0;
        int uvStep = 0;
    };

    static std::vector<double> grid(const Planes &p)
    {
        constexpr int cellWidth = kWidth / kColumns;
        constexpr int cellHeight = kHeight / kRows;
        std::vector<double> cells;
        cells.reserve(kColumns * kRows * kParts);
        for (int cell = 0; cell < kColumns * kRows; ++cell) {
            const int left = cell % kColumns * cellWidth;
            const int top = cell / kColumns * cellHeight;
            long y = 0;
            long u = 0;
            long v = 0;
            for (int r = top; r < top + cellHeight; ++r) {
                for (int c = left; c < left + cellWidth; ++c) {
                    y += p.y[r * p.yRow + c];
                    const int uv = r / 2 * p.uvRow + c / 2 * p.uvStep;
                    u += p.u[uv];
                    v += p.v[uv];
                }
            }
            constexpr double count = cellWidth * cellHeight;
            cells.insert(cells.end(), {y / count, u / count, v / count});
        }
        return cells;
    }

    static QImage picture(const Planes &p)
    {
        const auto &curve = screenCurve();
        const auto shown = [&curve](double value) { return curve[size_t(std::clamp(value, 0.0, 255.0))]; };
        QImage image(kWidth, kHeight, QImage::Format_RGBX8888);
        for (int r = 0; r < kHeight; ++r) {
            uchar *out = image.scanLine(r);
            for (int c = 0; c < kWidth; ++c, out += 4) {
                const int uv = r / 2 * p.uvRow + c / 2 * p.uvStep;
                const float y = p.y[r * p.yRow + c];
                const float cb = p.u[uv] - 128.0f;
                const float cr = p.v[uv] - 128.0f;
                out[0] = shown(y + 1.402f * cr);
                out[1] = shown(y - 0.344136f * cb - 0.714136f * cr);
                out[2] = shown(y + 1.772f * cb);
                out[3] = 255;
            }
        }
        return image;
    }

    // Held while a picture is read; see the destructor.
    std::mutex m_reading;
    bool m_closing = false;
    OnPicture m_onPicture;
    OnExposure m_onExposure;
    OnLost m_onLost;
    ACameraManager *m_manager = nullptr;
    ACameraDevice *m_device = nullptr;
    AImageReader *m_reader = nullptr;
    ACaptureSessionOutputContainer *m_outputs = nullptr;
    ACaptureSessionOutput *m_output = nullptr;
    ACameraOutputTarget *m_target = nullptr;
    ACaptureRequest *m_request = nullptr;
    ACameraCaptureSession *m_session = nullptr;
    // The system keeps pointers to these.
    ACameraDevice_StateCallbacks m_deviceEvents{};
    ACameraCaptureSession_stateCallbacks m_sessionEvents{};
    AImageReader_ImageListener m_imageEvents{};
    int64_t m_timeMin = 0;
    int64_t m_timeMax = 0;
    int32_t m_isoMin = 0;
    int32_t m_isoMax = 0;
    double m_fixed = 0;
};

namespace {

// Nobody touches the phone while the lamps are moved; it must not go dark.
void keepScreenOn(bool on)
{
    static constexpr jint kFlagKeepScreenOn = 0x80;     // WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
    QNativeInterface::QAndroidApplication::runOnAndroidMainThread([on] {
        const QJniObject activity = QNativeInterface::QAndroidApplication::context();
        const QJniObject window = activity.callObjectMethod("getWindow", "()Landroid/view/Window;");
        if (window.isValid()) {
            window.callMethod<void>(on ? "addFlags" : "clearFlags", "(I)V", kFlagKeepScreenOn);
        }
    });
}

} // namespace

#else

// No camera to hold on the desktop: `available` is false and no page opens it.
class FixedCamera::Device
{
public:
    bool automatic() { return false; }
    bool fix(double) { return false; }
    double fixed() const { return 0; }
};

#endif

FixedCamera::FixedCamera(QObject *parent)
    : QObject(parent)
{
    // The system takes the camera from an app out of sight; it starts again when the app is back.
    connect(qGuiApp, &QGuiApplication::applicationStateChanged, this, [this](Qt::ApplicationState state) {
        if (state == Qt::ApplicationActive && m_wanted && m_granted && !m_device) {
            start();
        }
        if (state == Qt::ApplicationSuspended || state == Qt::ApplicationHidden) {
            stop();
        }
    });
}

FixedCamera::~FixedCamera() = default;

bool FixedCamera::available() const
{
#ifdef Q_OS_ANDROID
    return true;
#else
    return false;
#endif
}

bool FixedCamera::locked() const
{
    return m_locked;
}

QString FixedCamera::error() const
{
    return m_error;
}

QVideoSink *FixedCamera::videoSink() const
{
    return m_sink;
}

void FixedCamera::setVideoSink(QVideoSink *sink)
{
    m_sink = sink;
}

void FixedCamera::open()
{
    if (!available() || m_wanted) {
        return;
    }
    m_wanted = true;
    m_error.clear();
    Q_EMIT errorChanged();

    ::ask(this, QCameraPermission{}, [this](bool granted) {
        m_granted = granted;
        // Back before the answer came: no camera.
        if (!m_wanted || m_device) {
            return;
        }
        if (!granted) {
            fail(kKeyDenied);
            return;
        }
        start();
    });
}

void FixedCamera::close()
{
    m_wanted = false;
    stop();
}

void FixedCamera::start()
{
#ifdef Q_OS_ANDROID
    const int run = ++m_run;
    // From the system's threads to this one; what an earlier run still sends is dropped.
    const auto post = [this, run](auto work) {
        QMetaObject::invokeMethod(this, [this, run, work = std::move(work)]() mutable {
            if (run == m_run) {
                work();
            }
        }, Qt::QueuedConnection);
    };

    m_device = std::make_unique<Device>();
    const char *key = m_device->open(
        [this, post](qint64 time, Picture picture) {
            post([this, time, picture = std::move(picture)]() mutable { onPicture(time, std::move(picture)); });
        },
        [this, post](qint64 time, Exposure exposure) { post([this, time, exposure] { onExposure(time, exposure); }); },
        [this, post] { post([this] { lose(); }); });
    if (key) {
        fail(key);
        return;
    }
    m_error.clear();
    Q_EMIT errorChanged();
    keepScreenOn(true);
    relock();
#endif
}

void FixedCamera::stop()
{
    if (!m_device) {
        return;
    }
    ++m_run;
    m_device.reset();
    m_pictures.clear();
    m_exposures.clear();
    m_last = QImage();
    enter(Phase::Off);
    setLocked(false);
#ifdef Q_OS_ANDROID
    keepScreenOn(false);
#endif
}

void FixedCamera::fail(const char *key)
{
    stop();
    m_device.reset();
    // open() works again: the person may have allowed the camera meanwhile.
    m_wanted = false;
    m_error = QLatin1String(key);
    Q_EMIT errorChanged();
}

// Another app took the camera, which Android may say before it says that this one is out of sight:
// it starts again when the app is back.
void FixedCamera::lose()
{
    stop();
    m_error = QLatin1String(kKeyFailed);
    Q_EMIT errorChanged();
}

void FixedCamera::setLocked(bool locked)
{
    if (m_locked == locked) {
        return;
    }
    m_locked = locked;
    Q_EMIT lockedChanged();
}

void FixedCamera::relock()
{
    if (!m_device) {
        return;
    }
    setLocked(false);
    m_tries = 0;
    m_device->automatic();
    enter(Phase::Settle);
}

QString FixedCamera::takePicture()
{
    if (m_last.isNull()) {
        return {};
    }
    QDir().mkpath(outboxFolder());
    const QString name = QStringLiteral("wall-%1.jpg").arg(QDateTime::currentMSecsSinceEpoch());

    return m_last.save(outboxFolder() + QLatin1Char('/') + name, "JPG", 90) ? name : QString();
}

void FixedCamera::enter(Phase phase)
{
    m_phase = phase;
    m_frames = 0;
    m_sum.clear();
    m_count = 0;
    m_light = 0;
    m_since = QDateTime::currentMSecsSinceEpoch();
}

void FixedCamera::ask(double light)
{
    m_device->fix(light);
    m_asked = m_device->fixed();
}

void FixedCamera::onPicture(qint64 time, Picture picture)
{
    m_last = picture.image;
    if (m_sink) {
        m_sink->setVideoFrame(QVideoFrame(picture.image));
    }
    m_pictures.insert_or_assign(time, std::move(picture));
    join(time);
}

void FixedCamera::onExposure(qint64 time, Exposure exposure)
{
    m_exposures.insert_or_assign(time, exposure);
    join(time);
}

void FixedCamera::join(qint64 time)
{
    while (m_pictures.size() > kKept) {
        m_pictures.erase(m_pictures.begin());
    }
    while (m_exposures.size() > kKept) {
        m_exposures.erase(m_exposures.begin());
    }
    const auto picture = m_pictures.find(time);
    const auto exposure = m_exposures.find(time);
    if (picture == m_pictures.end() || exposure == m_exposures.end()) {
        return;
    }
    const Picture p = std::move(picture->second);
    const Exposure e = exposure->second;
    m_pictures.erase(picture);
    m_exposures.erase(exposure);
    take(p, e);
}

// One picture with its exposure: the step the phase is at.
void FixedCamera::take(const Picture &picture, const Exposure &exposure)
{
    ++m_frames;
    if (m_phase == Phase::Off) {
        return;
    }
    if (m_phase == Phase::Settle) {
        settle(exposure);
        return;
    }
    if (!asked(exposure)) {
        return;
    }

    switch (m_phase) {
    case Phase::Aim:
        if (gather(picture, exposure, kAimFrames)) {
            aim(peak());
        }
        return;
    case Phase::Full:
        if (gather(picture, exposure, kCheckFrames)) {
            m_full = json();
            ask(m_asked / 2);
            enter(Phase::Half);
        }
        return;
    case Phase::Half:
        if (gather(picture, exposure, kCheckFrames)) {
            const QString half = json();
            ask(m_asked * 2);
            enter(Phase::Run);
            Q_EMIT response(m_full, half);
            setLocked(true);
        }
        return;
    default:
        run(picture, exposure);
    }
}

// Waits for the automatic exposure and starts from what it found.
void FixedCamera::settle(const Exposure &exposure)
{
    if (m_frames < kSettleFrames || (!exposure.settled && m_frames < kSettleMax)) {
        return;
    }
    ask(exposure.light());
    enter(Phase::Aim);
}

// False for a picture on its way when the exposure changed; a sensor that never obeys is an error.
bool FixedCamera::asked(const Exposure &exposure)
{
    if (exposure.light() > 0 && std::abs(stops(exposure.light(), m_asked)) <= kSameLight) {
        return true;
    }
    if (m_frames > kMissedMax && m_count == 0) {
        fail(kKeyFixed);
    }
    return false;
}

// How bright the bright part of the gathered picture is: the brightest channel of each cell, which
// clips first, on a green wall long before the sum does.
double FixedCamera::peak() const
{
    std::vector<double> lights;
    for (size_t i = 0; i < m_sum.size(); i += kParts) {
        const double y = m_sum[i] / m_count;
        const double cb = m_sum[i + 1] / m_count - 128;
        const double cr = m_sum[i + 2] / m_count - 128;
        lights.push_back(std::max({y + 1.402 * cr, y - 0.344136 * cb - 0.714136 * cr, y + 1.772 * cb}));
    }
    const auto at = lights.begin() + qsizetype(double(lights.size() - 1) * kPeakPart);
    std::nth_element(lights.begin(), at, lights.end());

    return *at;
}

// Sends the mean of the last pictures.
void FixedCamera::run(const Picture &picture, const Exposure &exposure)
{
    gather(picture, exposure, 0);
    if (QDateTime::currentMSecsSinceEpoch() - m_since < kFrameMs) {
        return;
    }
    const QString text = json();
    enter(Phase::Run);
    Q_EMIT frame(text);
}

// `peak`: how bright the bright part of the picture is at the exposure asked for.
void FixedCamera::aim(double peak)
{
    const double factor = peak > kClipped ? 0.25 : std::clamp(kPeak / std::max(peak, 1.0), 0.125, 8.0);
    const double before = m_asked;
    if (std::abs(std::log2(factor)) > kNearEnough && ++m_tries < kAimTries) {
        ask(m_asked * factor);
        // The sensor is at its end: this is as good as it gets.
        if (std::abs(stops(m_asked, before)) > kSameLight) {
            enter(Phase::Aim);
            return;
        }
    }
    enter(Phase::Full);
}

// Adds a picture to the sum; true once there are `frames`.
bool FixedCamera::gather(const Picture &picture, const Exposure &exposure, int frames)
{
    if (m_sum.empty()) {
        m_sum.assign(picture.cells.size(), 0.0);
    }
    for (size_t i = 0; i < m_sum.size(); ++i) {
        m_sum[i] += picture.cells[i];
    }
    ++m_count;
    m_light = exposure.light();

    return m_count >= frames;
}

// The mean of the gathered frames. Written by hand: 2304 numbers five times a second.
QString FixedCamera::json() const
{
    QByteArray text;
    text.reserve(qsizetype(m_sum.size()) * 7 + 64);
    text += "{\"columns\":" + QByteArray::number(kColumns) + ",\"exposure\":" + QByteArray::number(m_light, 'f', 4) + ",\"cells\":[";
    for (size_t i = 0; i < m_sum.size(); ++i) {
        if (i > 0) {
            text += ',';
        }
        text += QByteArray::number(m_sum[i] / std::max(1, m_count), 'f', 2);
    }
    text += "]}";

    return QString::fromLatin1(text);
}
