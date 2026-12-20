#pragma once

#include "lens_choice.h"

#include <QVideoFrame>
#include <functional>
#include <memory>
#include <string>
#include <vector>

// The back cameras for the Sucher, each lens the system lets the app open, with what a lens shows
// (`LensChoice::Camera`), and the pictures of the one open at a zoom. Two kinds behind this one
// face, so the Sucher above it is the same on every system:
//
//   Android         camera2 (NDK): the zoom ratio of a logical camera switches its lenses, which
//                   Qt Multimedia's crop cannot (finder_device_android.cpp)
//   Linux, others   Qt Multimedia; the lens is not told, so a phone's main lens is assumed
//                   (finder_device_qt.cpp)
class FinderDevice
{
public:
    // The catalogue key of why it does not run.
    static constexpr auto KeyFailed = "ui.error.camera_failed";

    // Each picture, on a thread of the system or Qt's.
    using OnFrame = std::function<void(QVideoFrame)>;
    // The system took the camera, or it does not start or take an order.
    using OnLost = std::function<void()>;

    static std::unique_ptr<FinderDevice> make();
    virtual ~FinderDevice() = default;

    // The back cameras, those with several lenses first.
    virtual std::vector<LensChoice::Camera> cameras() = 0;
    // Opens `id` and sends its pictures; the key of the failure when it knows none
    // such, else null; one that does not start is told as lost. One camera at a time: opening
    // another closes this one.
    virtual const char *open(const std::string &id, OnFrame frame, OnLost lost) = 0;
    // The zoom of the open camera, within its range.
    virtual void zoom(double ratio) = 0;
    // So many stops more or less light than the camera would choose; `Held` stands still at what it
    // had chosen when first asked to, and moves only with `stops`.
    enum class Meter { Automatic, Held };
    virtual void expose(double stops, Meter meter) = 0;
    // Whether the automatic exposure of the open camera stood still on the last picture.
    virtual bool settled() const = 0;
    // How many stops up and down the open camera can.
    virtual double exposureReach() const = 0;
    virtual void close() = 0;
};
