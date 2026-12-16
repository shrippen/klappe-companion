#include "camera_stream.h"

#include "android_camera.h"

namespace {

constexpr int kReaderImages = 3;

} // namespace

CameraStream::CameraStream()
    : m_manager(ACameraManager_create())
{
}

CameraStream::~CameraStream()
{
    close();
    ACameraManager_delete(m_manager);
}

void CameraStream::look(const std::function<Search(const char *, const ACameraMetadata *)> &see) const
{
    ACameraIdList *ids = nullptr;
    if (ACameraManager_getCameraIdList(m_manager, &ids) != ACAMERA_OK) {
        return;
    }
    Search search = Search::GoOn;
    for (int i = 0; i < ids->numCameras && search == Search::GoOn; ++i) {
        ACameraMetadata *facts = nullptr;
        if (ACameraManager_getCameraCharacteristics(m_manager, ids->cameraIds[i], &facts) != ACAMERA_OK) {
            continue;
        }
        search = see(ids->cameraIds[i], facts);
        ACameraMetadata_free(facts);
    }
    ACameraManager_deleteCameraIdList(ids);
}

bool CameraStream::open(const char *id, QSize size, Events events, const Prepare &prepare)
{
    close();
    m_events = std::move(events);
    m_size = size;

    m_deviceEvents = {this, [](void *self, ACameraDevice *) { static_cast<CameraStream *>(self)->m_events.lost(); },
                      [](void *self, ACameraDevice *, int) { static_cast<CameraStream *>(self)->m_events.lost(); }};
    if (ACameraManager_openCamera(m_manager, id, &m_deviceEvents, &m_device) != ACAMERA_OK) {
        return false;
    }
    return connectReader() && connectSession(prepare) && repeat();
}

void CameraStream::close()
{
    if (m_session) {
        ACameraCaptureSession_stopRepeating(m_session);
        ACameraCaptureSession_close(m_session);
    }
    if (m_device) {
        ACameraDevice_close(m_device);
    }
    // AImageReader_delete waits for a picture being read while holding the lock that reading needs:
    // without this both would wait forever. Once the lock is free no picture is read, and a later
    // one sees `m_closing`.
    {
        const std::lock_guard lock(m_reading);
        m_closing = true;
    }
    free();
    const std::lock_guard lock(m_reading);
    m_closing = false;
}

bool CameraStream::repeat()
{
    ACameraCaptureSession_captureCallbacks events{};
    events.context = this;
    events.onCaptureCompleted = [](void *self, ACameraCaptureSession *, ACaptureRequest *, const ACameraMetadata *result) {
        static_cast<CameraStream *>(self)->m_events.result(result);
    };
    return ACameraCaptureSession_setRepeatingRequest(m_session, &events, 1, &m_request, nullptr) == ACAMERA_OK;
}

bool CameraStream::connectReader()
{
    if (AImageReader_new(m_size.width(), m_size.height(), AIMAGE_FORMAT_YUV_420_888, kReaderImages, &m_reader)
        != AMEDIA_OK) {
        return false;
    }
    m_imageEvents = {this, [](void *self, AImageReader *reader) { static_cast<CameraStream *>(self)->onImage(reader); }};
    return AImageReader_setImageListener(m_reader, &m_imageEvents) == AMEDIA_OK;
}

bool CameraStream::connectSession(const Prepare &prepare)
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
    prepare(m_request);

    const auto nothing = [](void *, ACameraCaptureSession *) {};
    m_sessionEvents = {this, nothing, nothing, nothing};
    return ACameraDevice_createCaptureSession(m_device, m_outputs, &m_sessionEvents, &m_session) == ACAMERA_OK;
}

void CameraStream::onImage(AImageReader *reader)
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
        m_events.picture(time, std::move(frame));
    }
}

void CameraStream::free()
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
