#include "camera_device.h"

#include "camera_hold.h"

#ifdef Q_OS_ANDROID

#include "android_camera.h"
#include "camera_picture.h"

#include <QCoreApplication>
#include <QJniObject>
#include <algorithm>
#include <array>
#include <camera/NdkCameraCaptureSession.h>
#include <camera/NdkCameraDevice.h>
#include <camera/NdkCameraManager.h>
#include <camera/NdkCameraMetadata.h>
#include <cmath>
#include <media/NdkImageReader.h>
#include <mutex>

namespace {

// When the camera offers no 4:3 size of its own.
constexpr QSize kFallbackSize{640, 480};
constexpr int kRows = 24;

// Whole half-waves of mains light (50 Hz), so lamps do not flicker through the picture.
constexpr std::array kTimesMs = {40.0, 20.0, 10.0};

} // namespace

// The camera2 objects of one run.
class CameraDevice::System
{
public:
    ~System()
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

    const char *open(int rows, OnPicture picture, OnExposure exposure, OnLost lost)
    {
        m_onPicture = std::move(picture);
        m_onExposure = std::move(exposure);
        m_onLost = std::move(lost);
        m_rows = rows;
        m_manager = ACameraManager_create();

        const QByteArray id = find();
        if (id.isEmpty()) {
            return KeyFixed;
        }
        m_deviceEvents = {this, [](void *self, ACameraDevice *) { static_cast<System *>(self)->m_onLost(); },
                          [](void *self, ACameraDevice *, int) { static_cast<System *>(self)->m_onLost(); }};
        if (ACameraManager_openCamera(m_manager, id.constData(), &m_deviceEvents, &m_device) != ACAMERA_OK) {
            return KeyFailed;
        }
        return connectReader() && connectSession() && repeat() ? nullptr : KeyFailed;
    }

    bool automatic()
    {
        const uint8_t on = ACAMERA_CONTROL_AE_MODE_ON;
        const uint8_t unlocked = ACAMERA_CONTROL_AWB_LOCK_OFF;
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_CONTROL_AE_MODE, 1, &on);
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_CONTROL_AWB_LOCK, 1, &unlocked);
        return repeat();
    }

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
        const QSize size = CameraPicture::sizeFor(AndroidCamera::sizes(facts), m_rows);
        m_size = size.isValid() ? size : kFallbackSize;
        return true;
    }

    bool connectReader()
    {
        if (AImageReader_new(m_size.width(), m_size.height(), AIMAGE_FORMAT_YUV_420_888, 3, &m_reader) != AMEDIA_OK) {
            return false;
        }
        m_imageEvents = {this, [](void *self, AImageReader *reader) { static_cast<System *>(self)->onImage(reader); }};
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

        // A curve that is known, so measuring can undo it: no contrast, no local brightening.
        const std::vector<float> points = CameraPicture::toneCurve();
        const uint8_t curve = ACAMERA_TONEMAP_MODE_CONTRAST_CURVE;
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_TONEMAP_MODE, 1, &curve);
        for (const uint32_t channel : {ACAMERA_TONEMAP_CURVE_RED, ACAMERA_TONEMAP_CURVE_GREEN, ACAMERA_TONEMAP_CURVE_BLUE}) {
            ACaptureRequest_setEntry_float(m_request, channel, uint32_t(points.size()), points.data());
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
            static_cast<System *>(self)->onResult(result);
        };
        return ACameraCaptureSession_setRepeatingRequest(m_session, &events, 1, &m_request, nullptr) == ACAMERA_OK;
    }

    void onResult(const ACameraMetadata *result)
    {
        ACameraMetadata_const_entry time;
        ACameraMetadata_const_entry ns;
        ACameraMetadata_const_entry iso;
        ACameraMetadata_const_entry state;
        ACameraMetadata_const_entry mode;
        if (ACameraMetadata_getConstEntry(result, ACAMERA_SENSOR_TIMESTAMP, &time) != ACAMERA_OK
            || ACameraMetadata_getConstEntry(result, ACAMERA_SENSOR_EXPOSURE_TIME, &ns) != ACAMERA_OK
            || ACameraMetadata_getConstEntry(result, ACAMERA_SENSOR_SENSITIVITY, &iso) != ACAMERA_OK) {
            return;
        }
        MeterFlow::Exposure exposure{ns.data.i64[0] / 1e6, double(iso.data.i32[0]), false};
        if (ACameraMetadata_getConstEntry(result, ACAMERA_CONTROL_AE_STATE, &state) == ACAMERA_OK) {
            exposure.settled = state.data.u8[0] == ACAMERA_CONTROL_AE_STATE_CONVERGED
                || state.data.u8[0] == ACAMERA_CONTROL_AE_STATE_FLASH_REQUIRED;
        }
        if (ACameraMetadata_getConstEntry(result, ACAMERA_CONTROL_AE_MODE, &mode) == ACAMERA_OK) {
            exposure.automatic = mode.data.u8[0] != ACAMERA_CONTROL_AE_MODE_OFF;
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
        const bool timed = AImage_getTimestamp(image, &time) == AMEDIA_OK;
        QVideoFrame frame = AndroidCamera::frame(image, m_size);
        AImage_delete(image);
        if (timed && frame.isValid()) {
            std::vector<double> cells = CameraPicture::grid(frame, Columns, kRows);
            m_onPicture(time, Picture{std::move(cells), std::move(frame)});
        }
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
    int m_rows = 0;
    QSize m_size;
    int64_t m_timeMin = 0;
    int64_t m_timeMax = 0;
    int32_t m_isoMin = 0;
    int32_t m_isoMax = 0;
    double m_fixed = 0;
};

bool CameraDevice::available()
{
    return true;
}

int CameraDevice::importance()
{
    const QJniObject info("android/app/ActivityManager$RunningAppProcessInfo");
    QJniObject::callStaticMethod<void>("android/app/ActivityManager", "getMyMemoryState",
                                       "(Landroid/app/ActivityManager$RunningAppProcessInfo;)V", info.object());
    return info.getField<jint>("importance");
}

void CameraDevice::keepScreenOn(bool on)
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

const char *CameraDevice::open(int rows, OnPicture picture, OnExposure exposure, OnLost lost)
{
    return m_system->open(rows, std::move(picture), std::move(exposure), std::move(lost));
}

void CameraDevice::automatic()
{
    m_system->automatic();
}

double CameraDevice::fix(double light)
{
    m_system->fix(light);
    return m_system->fixed();
}

#else

// No camera to hold on the desktop.
class CameraDevice::System
{
};

bool CameraDevice::available()
{
    return false;
}

// Always in front: there is no camera to hold anyway.
int CameraDevice::importance()
{
    return CameraHold::Foreground;
}

void CameraDevice::keepScreenOn(bool) { }

const char *CameraDevice::open(int, OnPicture, OnExposure, OnLost)
{
    return KeyFixed;
}

void CameraDevice::automatic() { }

double CameraDevice::fix(double)
{
    return 0;
}

#endif

CameraDevice::CameraDevice()
    : m_system(std::make_unique<System>())
{
}

CameraDevice::~CameraDevice() = default;
