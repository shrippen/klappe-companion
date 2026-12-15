#include "finder_device.h"

#include <QSize>
#include <QVideoFrameFormat>
#include <algorithm>
#include <camera/NdkCameraCaptureSession.h>
#include <camera/NdkCameraDevice.h>
#include <camera/NdkCameraManager.h>
#include <camera/NdkCameraMetadata.h>
#include <cstring>
#include <media/NdkImageReader.h>
#include <mutex>

namespace {

// The widest picture asked for: a still is saved as seen, about 2000 pixels wide (E-30).
constexpr int kWidestWanted = 2048;
// When the camera offers no 4:3 size of its own within that.
constexpr QSize kFallbackSize{1280, 960};
constexpr int kReaderImages = 3;
// ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS: format, width, height, input, per entry.
constexpr int kConfigParts = 4;

bool entry(const ACameraMetadata *facts, uint32_t tag, ACameraMetadata_const_entry *e)
{
    return ACameraMetadata_getConstEntry(facts, tag, e) == ACAMERA_OK && e->count > 0;
}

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

// The 4:3 size of the camera's own nearest below `kWidestWanted`.
QSize readerSize(const ACameraMetadata *facts)
{
    ACameraMetadata_const_entry e{};
    if (!entry(facts, ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS, &e)) {
        return kFallbackSize;
    }
    QSize best;
    for (uint32_t i = 0; i + kConfigParts <= e.count; i += kConfigParts) {
        const int32_t *c = e.data.i32 + i;
        const bool output = c[3] == ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS_OUTPUT;
        if (c[0] != AIMAGE_FORMAT_YUV_420_888 || !output || c[1] * 3 != c[2] * 4 || c[1] > kWidestWanted) {
            continue;
        }
        if (c[1] > best.width()) {
            best = QSize(c[1], c[2]);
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
        *camera = {id, size.data.f[0], focal.data.f[0], zoomMin, zoomMax};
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
        return ACameraCaptureSession_setRepeatingRequest(m_session, nullptr, 1, &m_request, nullptr) == ACAMERA_OK;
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
        QVideoFrame frame = copy(image);
        AImage_delete(image);
        if (frame.isValid()) {
            m_onFrame(std::move(frame));
        }
    }

    // The picture as Qt shows it: Y, then Cb and Cr as the camera lays them out. Two lie in turn in
    // one plane on most phones (NV21 or NV12), copied row by row; else each is gathered.
    QVideoFrame copy(AImage *image) const
    {
        uint8_t *y = nullptr;
        uint8_t *u = nullptr;
        uint8_t *v = nullptr;
        int size = 0;
        int32_t yRow = 0;
        int32_t uvRow = 0;
        int32_t uvStep = 0;
        const bool whole = AImage_getPlaneData(image, 0, &y, &size) == AMEDIA_OK
            && AImage_getPlaneData(image, 1, &u, &size) == AMEDIA_OK
            && AImage_getPlaneData(image, 2, &v, &size) == AMEDIA_OK
            && AImage_getPlaneRowStride(image, 0, &yRow) == AMEDIA_OK
            && AImage_getPlaneRowStride(image, 1, &uvRow) == AMEDIA_OK
            && AImage_getPlanePixelStride(image, 1, &uvStep) == AMEDIA_OK;
        if (!whole) {
            return {};
        }

        const bool nv21 = uvStep == 2 && u == v + 1;
        const bool nv12 = uvStep == 2 && v == u + 1;
        const auto kind = nv21 ? QVideoFrameFormat::Format_NV21
            : nv12             ? QVideoFrameFormat::Format_NV12
                               : QVideoFrameFormat::Format_YUV420P;
        QVideoFrameFormat format(m_size, kind);
        format.setColorSpace(QVideoFrameFormat::ColorSpace_BT601);
        format.setColorRange(QVideoFrameFormat::ColorRange_Full);
        QVideoFrame frame(format);
        if (!frame.map(QVideoFrame::WriteOnly)) {
            return {};
        }

        const int w = m_size.width();
        const int h = m_size.height();
        rows(y, yRow, frame.bits(0), frame.bytesPerLine(0), w, h);
        if (nv21 || nv12) {
            rows(nv21 ? v : u, uvRow, frame.bits(1), frame.bytesPerLine(1), w, h / 2);
        } else {
            gather(u, uvRow, uvStep, frame.bits(1), frame.bytesPerLine(1), w / 2, h / 2);
            gather(v, uvRow, uvStep, frame.bits(2), frame.bytesPerLine(2), w / 2, h / 2);
        }
        frame.unmap();
        frame.setRotation(QtVideo::Rotation(m_turn));

        return frame;
    }

    static void rows(const uint8_t *from, int fromRow, uchar *to, int toRow, int width, int height)
    {
        for (int r = 0; r < height; ++r) {
            std::memcpy(to + r * toRow, from + r * fromRow, size_t(width));
        }
    }

    static void gather(const uint8_t *from, int fromRow, int step, uchar *to, int toRow, int width, int height)
    {
        for (int r = 0; r < height; ++r) {
            for (int c = 0; c < width; ++c) {
                to[r * toRow + c] = from[r * fromRow + c * step];
            }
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
    int m_turn = 0;
};

} // namespace

std::unique_ptr<FinderDevice> FinderDevice::make()
{
    return std::make_unique<AndroidFinder>();
}
