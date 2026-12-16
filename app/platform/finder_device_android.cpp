#include "finder_device.h"

#include "android_camera.h"

#include <QSize>
#include <algorithm>
#include <camera/NdkCameraCaptureSession.h>
#include <camera/NdkCameraDevice.h>
#include <camera/NdkCameraManager.h>
#include <camera/NdkCameraMetadata.h>
#include <cmath>
#include <media/NdkImageReader.h>
#include <mutex>
#include <optional>

namespace {

using AndroidCamera::entry;

// The widest picture asked for: a still is saved as seen, about 2000 pixels wide (E-30).
constexpr int kWidestWanted = 2048;
// When the camera offers no 4:3 size of its own within that.
constexpr QSize kFallbackSize{1280, 960};
constexpr int kReaderImages = 3;

bool has(const ACameraMetadata *facts, uint32_t tag, uint8_t value)
{
    ACameraMetadata_const_entry e{};
    if (!entry(facts, tag, &e)) {
        return false;
    }
    return std::find(e.data.u8, e.data.u8 + e.count, value) != e.data.u8 + e.count;
}

// The zoom range: the ratio of a camera with several lenses (Android 11), else the crop.
std::pair<double, double> zoomRange(const ACameraMetadata *facts)
{
    ACameraMetadata_const_entry e{};
    if (entry(facts, ACAMERA_CONTROL_ZOOM_RATIO_RANGE, &e) && e.count >= 2) {
        return {e.data.f[0], e.data.f[1]};
    }
    if (entry(facts, ACAMERA_SCALER_AVAILABLE_MAX_DIGITAL_ZOOM, &e)) {
        return {1, std::max(1.0f, e.data.f[0])};
    }
    return {1, 1};
}

// The focal length as calibrated at the factory, where the camera tells it; else `nominalMm`.
double focalOf(const ACameraMetadata *facts, double nominalMm, double widthMm)
{
    ACameraMetadata_const_entry measured{};
    ACameraMetadata_const_entry array{};
    if (!entry(facts, ACAMERA_LENS_INTRINSIC_CALIBRATION, &measured)
        || !entry(facts, ACAMERA_SENSOR_INFO_PRE_CORRECTION_ACTIVE_ARRAY_SIZE, &array) || array.count < 4) {
        return nominalMm;
    }
    return LensChoice::measuredFocal(nominalMm, widthMm, array.data.i32[2], measured.data.f[0]);
}

// The 4:3 size of the camera's own nearest below `kWidestWanted`.
QSize readerSize(const ACameraMetadata *facts)
{
    QSize best;
    for (const QSize &size : AndroidCamera::sizes(facts)) {
        if (size.width() <= kWidestWanted && size.width() > best.width()) {
            best = size;
        }
    }
    return best.isValid() ? best : kFallbackSize;
}

class AndroidFinder final : public FinderDevice
{
public:
    AndroidFinder()
        : m_manager(ACameraManager_create())
    {
    }

    ~AndroidFinder() override
    {
        close();
        ACameraManager_delete(m_manager);
    }

    std::vector<LensChoice::Camera> cameras() override
    {
        std::vector<LensChoice::Camera> many;
        std::vector<LensChoice::Camera> single;
        ACameraIdList *ids = nullptr;
        if (ACameraManager_getCameraIdList(m_manager, &ids) != ACAMERA_OK) {
            return {};
        }
        for (int i = 0; i < ids->numCameras; ++i) {
            ACameraMetadata *facts = nullptr;
            if (ACameraManager_getCameraCharacteristics(m_manager, ids->cameraIds[i], &facts) != ACAMERA_OK) {
                continue;
            }
            LensChoice::Camera camera;
            if (describe(ids->cameraIds[i], facts, &camera)) {
                const bool logical = has(facts, ACAMERA_REQUEST_AVAILABLE_CAPABILITIES,
                                         ACAMERA_REQUEST_AVAILABLE_CAPABILITIES_LOGICAL_MULTI_CAMERA);
                (logical ? many : single).push_back(camera);
            }
            ACameraMetadata_free(facts);
        }
        ACameraManager_deleteCameraIdList(ids);

        many.insert(many.end(), single.begin(), single.end());
        return many;
    }

    const char *open(const std::string &id, OnFrame frame, OnLost lost) override
    {
        close();
        m_onFrame = std::move(frame);
        m_onLost = std::move(lost);

        ACameraMetadata *facts = nullptr;
        if (ACameraManager_getCameraCharacteristics(m_manager, id.c_str(), &facts) != ACAMERA_OK) {
            return KeyFailed;
        }
        learn(facts);
        ACameraMetadata_free(facts);

        m_deviceEvents = {this, [](void *self, ACameraDevice *) { static_cast<AndroidFinder *>(self)->m_onLost(); },
                          [](void *self, ACameraDevice *, int) { static_cast<AndroidFinder *>(self)->m_onLost(); }};
        if (ACameraManager_openCamera(m_manager, id.c_str(), &m_deviceEvents, &m_device) != ACAMERA_OK) {
            return KeyFailed;
        }
        return connectReader() && connectSession() && repeat() ? nullptr : KeyFailed;
    }

    void zoom(double ratio) override
    {
        if (!m_request) {
            return;
        }
        m_ratio = std::clamp(ratio, m_zoomMin, m_zoomMax);
        setZoom();
        repeat();
    }

    void expose(double stops, Meter meter) override
    {
        if (!m_request || m_exposureStep <= 0) {
            return;
        }
        if (meter == Meter::Held && m_byHand && (m_held.light || hold())) {
            fix(*m_held.light * std::exp2(stops));
        } else {
            moveAutomatic(stops, meter);
        }
        repeat();
    }

    bool settled() const override
    {
        const std::lock_guard lock(m_seeing);
        return m_automatic.settled();
    }

    double exposureReach() const override
    {
        return m_exposureStep * m_exposureSteps;
    }

    void close() override
    {
        if (m_session) {
            ACameraCaptureSession_stopRepeating(m_session);
            ACameraCaptureSession_close(m_session);
        }
        if (m_device) {
            ACameraDevice_close(m_device);
        }
        // AImageReader_delete waits for a picture being read while holding the lock reading needs
        // (see CameraDevice): once the lock is free no picture is read.
        {
            const std::lock_guard lock(m_reading);
            m_closing = true;
        }
        free();
        const std::lock_guard lock(m_reading);
        m_closing = false;
    }

private:
    // The camera goes on choosing, so many stops off. One that takes no exposure of ours is locked
    // to stand still: the stops may then not move it back (Pixel 4, 15.12.2026).
    void moveAutomatic(double stops, Meter meter)
    {
        m_held = {};
        const int32_t steps = std::clamp(int32_t(std::lround(stops / m_exposureStep)), -m_exposureSteps, m_exposureSteps);
        const uint8_t on = ACAMERA_CONTROL_AE_MODE_ON;
        const uint8_t lock = meter == Meter::Held ? ACAMERA_CONTROL_AE_LOCK_ON : ACAMERA_CONTROL_AE_LOCK_OFF;
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_CONTROL_AE_MODE, 1, &on);
        ACaptureRequest_setEntry_i32(m_request, ACAMERA_CONTROL_AE_EXPOSURE_COMPENSATION, 1, &steps);
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_CONTROL_AE_LOCK, 1, &lock);
    }

    // Takes over what the camera chose last, without the stops it was moved; false before a picture.
    bool hold()
    {
        const std::lock_guard lock(m_seeing);
        m_held = {m_automatic.light(), m_boost};
        return m_held.light.has_value();
    }

    void fix(double light)
    {
        const SensorLight::Split split = m_sensor.split(light);
        const uint8_t off = ACAMERA_CONTROL_AE_MODE_OFF;
        const int32_t boost = m_held.boost;
        ACaptureRequest_setEntry_u8(m_request, ACAMERA_CONTROL_AE_MODE, 1, &off);
        ACaptureRequest_setEntry_i64(m_request, ACAMERA_SENSOR_EXPOSURE_TIME, 1, &split.ns);
        ACaptureRequest_setEntry_i32(m_request, ACAMERA_SENSOR_SENSITIVITY, 1, &split.iso);
        // The camera brightens the picture after the sensor too, which time and gain do not tell.
        if (boost > 0) {
            ACaptureRequest_setEntry_i32(m_request, ACAMERA_CONTROL_POST_RAW_SENSITIVITY_BOOST, 1, &boost);
        }
    }

    // What the automatic exposure did for a picture, for hold().
    void onResult(const ACameraMetadata *result)
    {
        ACameraMetadata_const_entry mode{};
        ACameraMetadata_const_entry ns{};
        ACameraMetadata_const_entry iso{};
        ACameraMetadata_const_entry boost{};
        ACameraMetadata_const_entry state{};
        ACameraMetadata_const_entry steps{};
        if (!entry(result, ACAMERA_CONTROL_AE_MODE, &mode) || mode.data.u8[0] == ACAMERA_CONTROL_AE_MODE_OFF
            || !entry(result, ACAMERA_SENSOR_EXPOSURE_TIME, &ns) || !entry(result, ACAMERA_SENSOR_SENSITIVITY, &iso)) {
            return;
        }
        const bool searching = entry(result, ACAMERA_CONTROL_AE_STATE, &state)
            && (state.data.u8[0] == ACAMERA_CONTROL_AE_STATE_INACTIVE
                || state.data.u8[0] == ACAMERA_CONTROL_AE_STATE_SEARCHING);
        const double stops = entry(result, ACAMERA_CONTROL_AE_EXPOSURE_COMPENSATION, &steps)
            ? steps.data.i32[0] * m_exposureStep
            : 0;
        const std::lock_guard lock(m_seeing);
        if (!m_automatic.saw(ns.data.i64[0] / 1e6 * iso.data.i32[0], stops, !searching)) {
            return;
        }
        m_boost = entry(result, ACAMERA_CONTROL_POST_RAW_SENSITIVITY_BOOST, &boost) ? boost.data.i32[0] : 0;
    }

    static bool describe(const char *id, const ACameraMetadata *facts, LensChoice::Camera *camera)
    {
        ACameraMetadata_const_entry size{};
        ACameraMetadata_const_entry focal{};
        const bool back = has(facts, ACAMERA_LENS_FACING, ACAMERA_LENS_FACING_BACK);
        if (!back || !entry(facts, ACAMERA_SENSOR_INFO_PHYSICAL_SIZE, &size)
            || !entry(facts, ACAMERA_LENS_INFO_AVAILABLE_FOCAL_LENGTHS, &focal)) {
            return false;
        }
        const auto [zoomMin, zoomMax] = zoomRange(facts);
        *camera = {id, size.data.f[0], focalOf(facts, focal.data.f[0], size.data.f[0]), zoomMin, zoomMax};
        return true;
    }

    // What the open camera needs: its size, how it zooms, how it is turned.
    void learn(const ACameraMetadata *facts)
    {
        ACameraMetadata_const_entry e{};
        m_size = readerSize(facts);
        std::tie(m_zoomMin, m_zoomMax) = zoomRange(facts);
        m_ratio = std::max(1.0, m_zoomMin);
        m_byRatio = entry(facts, ACAMERA_CONTROL_ZOOM_RATIO_RANGE, &e);
        m_active = entry(facts, ACAMERA_SENSOR_INFO_ACTIVE_ARRAY_SIZE, &e)
            ? QSize(e.data.i32[2], e.data.i32[3])
            : QSize();
        m_turn = entry(facts, ACAMERA_SENSOR_ORIENTATION, &e) ? e.data.i32[0] : 0;
        m_byHand = AndroidCamera::sensorLight(facts, &m_sensor);
        m_held = {};
        {
            const std::lock_guard lock(m_seeing);
            m_automatic = {};
            m_boost = 0;
        }
        ACameraMetadata_const_entry step{};
        ACameraMetadata_const_entry range{};
        const bool moves = entry(facts, ACAMERA_CONTROL_AE_COMPENSATION_STEP, &step)
            && entry(facts, ACAMERA_CONTROL_AE_COMPENSATION_RANGE, &range) && range.count >= 2
            && step.data.r[0].denominator != 0;
        m_exposureStep = moves ? double(step.data.r[0].numerator) / step.data.r[0].denominator : 0;
        m_exposureSteps = moves ? std::min(-range.data.i32[0], range.data.i32[1]) : 0;
    }

    bool connectReader()
    {
        if (AImageReader_new(m_size.width(), m_size.height(), AIMAGE_FORMAT_YUV_420_888, kReaderImages, &m_reader)
            != AMEDIA_OK) {
            return false;
        }
        m_imageEvents = {this, [](void *self, AImageReader *reader) { static_cast<AndroidFinder *>(self)->onImage(reader); }};
        return AImageReader_setImageListener(m_reader, &m_imageEvents) == AMEDIA_OK;
    }

    bool connectSession()
    {
        ANativeWindow *window = nullptr;
        m_sessionEvents = {this, [](void *, ACameraCaptureSession *) {}, [](void *, ACameraCaptureSession *) {},
                           [](void *, ACameraCaptureSession *) {}};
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
        setZoom();
        return ACameraDevice_createCaptureSession(m_device, m_outputs, &m_sessionEvents, &m_session) == ACAMERA_OK;
    }

    bool repeat()
    {
        ACameraCaptureSession_captureCallbacks events{};
        events.context = this;
        events.onCaptureCompleted = [](void *self, ACameraCaptureSession *, ACaptureRequest *, const ACameraMetadata *result) {
            static_cast<AndroidFinder *>(self)->onResult(result);
        };
        return ACameraCaptureSession_setRepeatingRequest(m_session, &events, 1, &m_request, nullptr) == ACAMERA_OK;
    }

    // The ratio switches the lenses of a camera that has several; an older one crops the sensor.
    void setZoom()
    {
        if (m_byRatio) {
            const float ratio = float(m_ratio);
            ACaptureRequest_setEntry_float(m_request, ACAMERA_CONTROL_ZOOM_RATIO, 1, &ratio);
            return;
        }
        if (!m_active.isValid()) {
            return;
        }
        const int width = int(m_active.width() / m_ratio);
        const int height = int(m_active.height() / m_ratio);
        const int32_t crop[4] = {(m_active.width() - width) / 2, (m_active.height() - height) / 2, width, height};
        ACaptureRequest_setEntry_i32(m_request, ACAMERA_SCALER_CROP_REGION, 4, crop);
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
        QVideoFrame frame = AndroidCamera::frame(image, m_size);
        AImage_delete(image);
        if (frame.isValid()) {
            frame.setRotation(QtVideo::Rotation(m_turn));
            m_onFrame(std::move(frame));
        }
    }

    void free()
    {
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
        m_session = nullptr;
        m_device = nullptr;
        m_request = nullptr;
        m_target = nullptr;
        m_outputs = nullptr;
        m_output = nullptr;
        m_reader = nullptr;
    }

    std::mutex m_reading;
    bool m_closing = false;
    OnFrame m_onFrame;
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
    QSize m_size;
    QSize m_active;
    double m_zoomMin = 1;
    double m_zoomMax = 1;
    double m_ratio = 1;
    bool m_byRatio = false;
    // The exposure moves in steps of so many stops, as many up as down.
    double m_exposureStep = 0;
    int32_t m_exposureSteps = 0;
    // An exposure of ours: what the sensor can, and what is held: light in ms times ISO (none when
    // the camera chooses) and the brightening after the sensor.
    SensorLight m_sensor;
    bool m_byHand = false;
    struct Held {
        std::optional<double> light;
        int32_t boost = 0;
    } m_held;
    // The last automatic exposure and its brightening; written by the system's thread.
    mutable std::mutex m_seeing;
    AutomaticLight m_automatic;
    int32_t m_boost = 0;
    int m_turn = 0;
};

} // namespace

std::unique_ptr<FinderDevice> FinderDevice::make()
{
    return std::make_unique<AndroidFinder>();
}
