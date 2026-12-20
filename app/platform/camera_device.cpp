#include "camera_device.h"

#include "camera_hold.h"

#ifdef Q_OS_ANDROID

#include "android_camera.h"
#include "camera_picture.h"
#include "camera_stream.h"

#include <QCoreApplication>
#include <QJniObject>
#include <atomic>

namespace {

// When the camera offers no 4:3 size of its own.
constexpr QSize kFallbackSize{640, 480};
constexpr int kRows = 24;

} // namespace

// The stream of one run and what a fixed exposure writes into its request.
class CameraDevice::System
{
public:
    const char *open(int rows, OnPicture picture, OnExposure exposure, OnLost lost)
    {
        m_rows = rows;
        const QByteArray id = find();
        if (id.isEmpty()) {
            return KeyFixed;
        }

        CameraStream::Events events;
        events.picture = [this, picture = std::move(picture)](qint64 time, QVideoFrame frame) {
            std::vector<double> cells;
            if (m_grid == Grid::Each) {
                cells = CameraPicture::grid(frame, Columns, kRows);
            }
            picture(time, Picture{std::move(cells), std::move(frame)});
        };
        events.result = [exposure = std::move(exposure)](const ACameraMetadata *result) { onResult(result, exposure); };
        events.lost = std::move(lost);

        m_stream.open(id.constData(), {m_size}, std::move(events), setCurve);
        return nullptr;
    }

    void automatic()
    {
        m_stream.change([](ACaptureRequest *request) {
            const uint8_t on = ACAMERA_CONTROL_AE_MODE_ON;
            const uint8_t unlocked = ACAMERA_CONTROL_AWB_LOCK_OFF;
            ACaptureRequest_setEntry_u8(request, ACAMERA_CONTROL_AE_MODE, 1, &on);
            ACaptureRequest_setEntry_u8(request, ACAMERA_CONTROL_AWB_LOCK, 1, &unlocked);
        });
    }

    // Returns the exposure really asked for, within what the sensor can.
    double fix(double light)
    {
        const SensorLight::Split split = m_sensor.split(light);
        m_stream.change([split](ACaptureRequest *request) {
            const uint8_t locked = ACAMERA_CONTROL_AWB_LOCK_ON;
            AndroidCamera::setLight(request, split);
            ACaptureRequest_setEntry_u8(request, ACAMERA_CONTROL_AWB_LOCK, 1, &locked);
        });
        return split.light();
    }

    void grid(Grid wanted) { m_grid = wanted; }

private:
    // The first back camera that takes a fixed exposure and a tone curve of ours.
    QByteArray find()
    {
        QByteArray found;
        m_stream.look([this, &found](const char *id, const ACameraMetadata *facts) {
            if (!fits(facts)) {
                return CameraStream::Search::GoOn;
            }
            found = id;
            return CameraStream::Search::Found;
        });
        return found;
    }

    bool fits(const ACameraMetadata *facts)
    {
        const bool fit = AndroidCamera::has(facts, ACAMERA_LENS_FACING, ACAMERA_LENS_FACING_BACK)
            && AndroidCamera::has(facts, ACAMERA_TONEMAP_AVAILABLE_TONE_MAP_MODES, ACAMERA_TONEMAP_MODE_CONTRAST_CURVE)
            && AndroidCamera::sensorLight(facts, &m_sensor);
        if (!fit) {
            return false;
        }
        const QSize size = CameraPicture::sizeFor(AndroidCamera::sizes(facts, AIMAGE_FORMAT_YUV_420_888), m_rows);
        m_size = size.isValid() ? size : kFallbackSize;
        return true;
    }

    // A curve that is known, so measuring can undo it: no contrast, no local brightening.
    static void setCurve(ACaptureRequest *request)
    {
        const std::vector<float> points = CameraPicture::toneCurve();
        const uint8_t curve = ACAMERA_TONEMAP_MODE_CONTRAST_CURVE;
        ACaptureRequest_setEntry_u8(request, ACAMERA_TONEMAP_MODE, 1, &curve);
        for (const uint32_t channel : {ACAMERA_TONEMAP_CURVE_RED, ACAMERA_TONEMAP_CURVE_GREEN, ACAMERA_TONEMAP_CURVE_BLUE}) {
            ACaptureRequest_setEntry_float(request, channel, uint32_t(points.size()), points.data());
        }
    }

    static void onResult(const ACameraMetadata *result, const OnExposure &onExposure)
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
        onExposure(time.data.i64[0], exposure);
    }

    int m_rows = 0;
    QSize m_size;
    SensorLight m_sensor;
    // Read on the camera's thread.
    std::atomic<Grid> m_grid{Grid::Each};
    // Last: nothing more comes from it before the rest goes.
    CameraStream m_stream;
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
    return m_system->fix(light);
}

void CameraDevice::grid(Grid wanted)
{
    m_system->grid(wanted);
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

void CameraDevice::grid(Grid) { }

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
