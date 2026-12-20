#pragma once

#include <QByteArray>
#include <QSize>
#include <QVideoFrame>
#include <QtTypes>
#include <camera/NdkCameraCaptureSession.h>
#include <camera/NdkCameraDevice.h>
#include <camera/NdkCameraManager.h>
#include <camera/NdkCameraMetadata.h>
#include <functional>
#include <media/NdkImageReader.h>
#include <mutex>

// One camera of the system that sends pictures: opened, one request that repeats, closed. Android
// only (camera2). What a picture is asked for (exposure, zoom, tone curve) is its users' part
// (camera_device.cpp, finder_device_android.cpp, photo_camera.cpp), who write it into request().
//
//   open ── device ── readers ── session ── repeat ──> picture, result ... lost
//                                        └─ shoot ───> photo
class CameraStream
{
public:
    // All on threads of the system.
    struct Events {
        // A picture and the sensor's time for it.
        std::function<void(qint64 time, QVideoFrame)> picture;
        // What the camera did for a picture.
        std::function<void(const ACameraMetadata *result)> result;
        // What shoot() asked for, in that order; only with a photo size.
        std::function<void(QByteArray jpeg)> photo;
        // The system took the camera.
        std::function<void()> lost;
    };
    // Writes into the request before it first runs.
    using Prepare = std::function<void(ACaptureRequest *)>;

    CameraStream();
    ~CameraStream();
    CameraStream(const CameraStream &) = delete;
    CameraStream &operator=(const CameraStream &) = delete;

    // Calls `see` with each camera of the system, until it says it has found its own.
    enum class Search { GoOn, Found };
    void look(const std::function<Search(const char *id, const ACameraMetadata *facts)> &see) const;

    struct Sizes {
        QSize picture;
        // None: no photos.
        QSize photo;
    };
    // Opens `id`; false if it does not run. One opened before is closed.
    bool open(const char *id, Sizes sizes, Events events, const Prepare &prepare);
    void close();

    // The request that repeats, null when closed. A change runs from the next repeat() on.
    ACaptureRequest *request() const { return m_request; }
    bool repeat();
    // One photo, its picture turned by `turn` degrees to stand upright; false if none will come.
    bool shoot(int turn);

private:
    // Where the camera writes one kind of picture.
    struct Output {
        AImageReader *reader = nullptr;
        ACaptureSessionOutput *output = nullptr;
        ACameraOutputTarget *target = nullptr;
        // The system keeps a pointer to it.
        AImageReader_ImageListener events{};
    };

    bool connect(Output &output, QSize size, int32_t format);
    static void free(Output &output);
    bool connectSession(const Prepare &prepare);
    void onImage(AImageReader *reader);
    void onPicture(AImage *image);
    void onPhoto(AImage *image);
    void free();

    // Held while a picture is read; see close().
    std::mutex m_reading;
    bool m_closing = false;
    Events m_events;
    Sizes m_sizes;
    ACameraManager *m_manager = nullptr;
    ACameraDevice *m_device = nullptr;
    ACaptureSessionOutputContainer *m_outputs = nullptr;
    Output m_pictures;
    Output m_photos;
    ACaptureRequest *m_request = nullptr;
    ACameraCaptureSession *m_session = nullptr;
    // The system keeps pointers to these.
    ACameraDevice_StateCallbacks m_deviceEvents{};
    ACameraCaptureSession_stateCallbacks m_sessionEvents{};
};
