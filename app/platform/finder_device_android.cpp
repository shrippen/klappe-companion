#include "finder_device.h"

#include "android_camera.h"
#include "automatic_light.h"
#include "camera_stream.h"

#include <QSize>
#include <algorithm>
#include <array>
#include <cmath>
#include <mutex>
#include <optional>

using namespace PhoneCamera;

namespace {

using AndroidCamera::entry;
using AndroidCamera::has;

// The widest picture asked for: a still is saved as seen, about 2000 pixels wide (E-30).
constexpr int kWidestWanted = 2048;
// When the camera offers no 4:3 size of its own within that.
constexpr QSize kFallbackSize{1280, 960};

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
    for (const QSize &size : AndroidCamera::sizes(facts, AIMAGE_FORMAT_YUV_420_888)) {
        if (size.width() <= kWidestWanted && size.width() > best.width()) {
            best = size;
        }
    }
    return best.isValid() ? best : kFallbackSize;
}

class AndroidFinder final : public FinderDevice
{
public:
    std::vector<LensChoice::Camera> cameras() override
    {
        std::vector<LensChoice::Camera> many;
        std::vector<LensChoice::Camera> single;
        m_stream.look([&many, &single](const char *id, const ACameraMetadata *facts) {
            LensChoice::Camera camera;
            if (describe(id, facts, &camera)) {
                const bool logical = has(facts, ACAMERA_REQUEST_AVAILABLE_CAPABILITIES,
                                         ACAMERA_REQUEST_AVAILABLE_CAPABILITIES_LOGICAL_MULTI_CAMERA);
                (logical ? many : single).push_back(camera);
            }
            return CameraStream::Search::GoOn;
        });

        many.insert(many.end(), single.begin(), single.end());
        return many;
    }

    bool open(const std::string &id, OnFrame frame, OnLost lost) override
    {
        close();

        bool known = false;
        m_stream.look([this, &id, &known](const char *other, const ACameraMetadata *facts) {
            if (id != other) {
                return CameraStream::Search::GoOn;
            }
            learn(facts);
            known = true;
            return CameraStream::Search::Found;
        });
        if (!known) {
            return false;
        }

        CameraStream::Events events;
        events.picture = [turn = QtVideo::Rotation(m_turn), show = std::move(frame)](qint64, QVideoFrame picture) {
            picture.setRotation(turn);
            show(std::move(picture));
        };
        events.result = [this](const ACameraMetadata *result) { onResult(result); };
        events.lost = std::move(lost);
        m_stream.open(id.c_str(), {m_size}, std::move(events), zoomed());
        return true;
    }

    void zoom(double ratio) override
    {
        m_ratio = std::clamp(ratio, m_zoomMin, m_zoomMax);
        m_stream.change(zoomed());
    }

    void expose(double stops, Meter meter) override
    {
        if (!m_stream.isOpen() || m_exposureStep <= 0) {
            return;
        }
        if (meter == Meter::Held && m_byHand && (m_held.light || hold())) {
            fix(*m_held.light * std::exp2(stops));
        } else {
            moveAutomatic(stops, meter);
        }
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

    void close() override { m_stream.close(); }

private:
    // The camera goes on choosing, so many stops off. One that takes no exposure of ours is locked
    // to stand still: the stops may then not move it back (Pixel 4, 15.12.2026).
    void moveAutomatic(double stops, Meter meter)
    {
        m_held = {};
        const int32_t steps = std::clamp(int32_t(std::lround(stops / m_exposureStep)), -m_exposureSteps, m_exposureSteps);
        const uint8_t on = ACAMERA_CONTROL_AE_MODE_ON;
        const uint8_t lock = meter == Meter::Held ? ACAMERA_CONTROL_AE_LOCK_ON : ACAMERA_CONTROL_AE_LOCK_OFF;
        m_stream.change([steps, on, lock](ACaptureRequest *request) {
            ACaptureRequest_setEntry_u8(request, ACAMERA_CONTROL_AE_MODE, 1, &on);
            ACaptureRequest_setEntry_i32(request, ACAMERA_CONTROL_AE_EXPOSURE_COMPENSATION, 1, &steps);
            ACaptureRequest_setEntry_u8(request, ACAMERA_CONTROL_AE_LOCK, 1, &lock);
        });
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
        m_stream.change([split, boost = m_held.boost](ACaptureRequest *request) {
            AndroidCamera::setLight(request, split);
            // The camera brightens the picture after the sensor too, which time and gain do not tell.
            if (boost > 0) {
                ACaptureRequest_setEntry_i32(request, ACAMERA_CONTROL_POST_RAW_SENSITIVITY_BOOST, 1, &boost);
            }
        });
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

    // The ratio switches the lenses of a camera that has several; an older one crops the sensor.
    CameraStream::Prepare zoomed() const
    {
        if (m_byRatio) {
            return [ratio = float(m_ratio)](ACaptureRequest *request) {
                ACaptureRequest_setEntry_float(request, ACAMERA_CONTROL_ZOOM_RATIO, 1, &ratio);
            };
        }
        if (!m_active.isValid()) {
            return [](ACaptureRequest *) {};
        }
        const int width = int(m_active.width() / m_ratio);
        const int height = int(m_active.height() / m_ratio);
        const std::array<int32_t, 4> crop{(m_active.width() - width) / 2, (m_active.height() - height) / 2, width, height};
        return [crop](ACaptureRequest *request) {
            ACaptureRequest_setEntry_i32(request, ACAMERA_SCALER_CROP_REGION, crop.size(), crop.data());
        };
    }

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
    // Last: nothing more comes from it before the rest goes.
    CameraStream m_stream;
};

} // namespace

std::unique_ptr<FinderDevice> FinderDevice::make()
{
    return std::make_unique<AndroidFinder>();
}
