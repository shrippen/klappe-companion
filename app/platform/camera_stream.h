#pragma once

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
// (camera_device.cpp, finder_device_android.cpp), who write it into request().
//
//   open ── device ── reader ── session ── repeat ──> picture, result ... lost
class CameraStream
{
public:
    // All on threads of the system.
    struct Events {
        // A picture and the sensor's time for it.
        std::function<void(qint64 time, QVideoFrame)> picture;
        // What the camera did for a picture.
        std::function<void(const ACameraMetadata *result)> result;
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

    // Opens `id`, its pictures `size` large; false if it does not run. One opened before is closed.
    bool open(const char *id, QSize size, Events events, const Prepare &prepare);
    void close();

    // The request that repeats, null when closed. A change runs from the next repeat() on.
    ACaptureRequest *request() const { return m_request; }
    bool repeat();

private:
    bool connectReader();
    bool connectSession(const Prepare &prepare);
    void onImage(AImageReader *reader);
    void free();

    // Held while a picture is read; see close().
    std::mutex m_reading;
    bool m_closing = false;
    Events m_events;
    QSize m_size;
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
};
