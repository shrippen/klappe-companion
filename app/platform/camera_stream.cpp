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

bool CameraStream::open(const char *id, Sizes sizes, Events events, const Prepare &prepare)
{
    close();
    m_events = std::move(events);
    m_sizes = sizes;

    m_deviceEvents = {this, [](void *self, ACameraDevice *) { static_cast<CameraStream *>(self)->m_events.lost(); },
                      [](void *self, ACameraDevice *, int) { static_cast<CameraStream *>(self)->m_events.lost(); }};
    if (ACameraManager_openCamera(m_manager, id, &m_deviceEvents, &m_device) != ACAMERA_OK
        || ACaptureSessionOutputContainer_create(&m_outputs) != ACAMERA_OK) {
        return false;
    }
    if (!connect(m_pictures, sizes.picture, AIMAGE_FORMAT_YUV_420_888)) {
        return false;
    }
    if (sizes.photo.isValid() && !connect(m_photos, sizes.photo, AIMAGE_FORMAT_JPEG)) {
        return false;
    }
    return connectSession(prepare) && repeat();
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

bool CameraStream::shoot(int turn)
{
    ACaptureRequest *request = nullptr;
    if (!m_session || !m_photos.target
        || ACameraDevice_createCaptureRequest(m_device, TEMPLATE_STILL_CAPTURE, &request) != ACAMERA_OK) {
        return false;
    }
    const int32_t degrees = turn;
    const bool asked = ACaptureRequest_addTarget(request, m_photos.target) == ACAMERA_OK
        && ACaptureRequest_setEntry_i32(request, ACAMERA_JPEG_ORIENTATION, 1, &degrees) == ACAMERA_OK
        && ACameraCaptureSession_capture(m_session, nullptr, 1, &request, nullptr) == ACAMERA_OK;
    ACaptureRequest_free(request);
    return asked;
}

bool CameraStream::connect(Output &output, QSize size, int32_t format)
{
    if (AImageReader_new(size.width(), size.height(), format, kReaderImages, &output.reader) != AMEDIA_OK) {
        return false;
    }
    output.events = {this, [](void *self, AImageReader *reader) { static_cast<CameraStream *>(self)->onImage(reader); }};
    ANativeWindow *window = nullptr;
    return AImageReader_setImageListener(output.reader, &output.events) == AMEDIA_OK
        && AImageReader_getWindow(output.reader, &window) == AMEDIA_OK
        && ACaptureSessionOutput_create(window, &output.output) == ACAMERA_OK
        && ACaptureSessionOutputContainer_add(m_outputs, output.output) == ACAMERA_OK
        && ACameraOutputTarget_create(window, &output.target) == ACAMERA_OK;
}

bool CameraStream::connectSession(const Prepare &prepare)
{
    const bool made = ACameraDevice_createCaptureRequest(m_device, TEMPLATE_PREVIEW, &m_request) == ACAMERA_OK
        && ACaptureRequest_addTarget(m_request, m_pictures.target) == ACAMERA_OK;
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
    // Of the pictures only the latest; that would drop a photo.
    const bool photo = reader == m_photos.reader;
    const auto acquire = photo ? AImageReader_acquireNextImage : AImageReader_acquireLatestImage;
    AImage *image = nullptr;
    if (acquire(reader, &image) != AMEDIA_OK || !image) {
        return;
    }
    if (photo) {
        onPhoto(image);
    } else {
        onPicture(image);
    }
    AImage_delete(image);
}

void CameraStream::onPicture(AImage *image)
{
    int64_t time = 0;
    const bool timed = AImage_getTimestamp(image, &time) == AMEDIA_OK;
    QVideoFrame frame = AndroidCamera::frame(image, m_sizes.picture);
    if (timed && frame.isValid()) {
        m_events.picture(time, std::move(frame));
    }
}

void CameraStream::onPhoto(AImage *image)
{
    uint8_t *bytes = nullptr;
    int count = 0;
    if (AImage_getPlaneData(image, 0, &bytes, &count) == AMEDIA_OK) {
        m_events.photo(QByteArray(reinterpret_cast<const char *>(bytes), count));
    }
}

void CameraStream::free(Output &output)
{
    if (output.target) {
        ACameraOutputTarget_free(output.target);
    }
    if (output.output) {
        ACaptureSessionOutput_free(output.output);
    }
    if (output.reader) {
        AImageReader_delete(output.reader);
    }
    output = {};
}

void CameraStream::free()
{
    if (m_request) {
        ACaptureRequest_free(m_request);
    }
    if (m_outputs) {
        ACaptureSessionOutputContainer_free(m_outputs);
    }
    free(m_pictures);
    free(m_photos);
    m_session = nullptr;
    m_device = nullptr;
    m_request = nullptr;
    m_outputs = nullptr;
}
