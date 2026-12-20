#pragma once

#include "meter_flow.h"

#include <QVideoFrame>
#include <QtTypes>
#include <functional>
#include <memory>
#include <vector>

// The system's back camera at an exposure of ours: one request that repeats, each picture as a grid
// and a frame for the screen. On Android only (NDK, camera2). It knows nothing of what the exposure is for.
class CameraDevice
{
public:
    // The catalogue keys of why it does not run.
    static constexpr auto KeyFailed = "ui.error.camera_failed";
    static constexpr auto KeyFixed = "ui.error.camera_fixed";

    // The grid of a picture: so many cells in a row.
    static constexpr int Columns = 32;

    struct Picture {
        // Row by row, each Y, Cb, Cr, in linear light; empty while none is wanted (`grid`).
        std::vector<double> cells;
        QVideoFrame frame;
    };
    // A picture and what the sensor did for it come apart, in either order, under one time. All
    // three come on threads of the system.
    using OnPicture = std::function<void(qint64 time, Picture)>;
    using OnExposure = std::function<void(qint64 time, MeterFlow::Exposure)>;
    using OnLost = std::function<void()>;

    CameraDevice();
    ~CameraDevice();

    // A camera this can hold: on a phone.
    static bool available();
    // Android's importance of this app's process now (ActivityManager.RunningAppProcessInfo).
    static int importance();
    // Nobody touches the phone while the lamps are moved; it must not go dark.
    static void keepScreenOn(bool on);

    // Pictures at least `rows` high, if the camera has them. The key when none can
    // do it, else null; one that does not start is told as lost.
    const char *open(int rows, OnPicture picture, OnExposure exposure, OnLost lost);
    // The automatic exposure and white balance, to start from.
    void automatic();
    // Whether pictures come with their grid, which costs a sixth of a core (Pixel 4).
    enum class Grid { Each, None };
    void grid(Grid wanted);
    // A fixed exposure of about `light` (ms times ISO), the white balance as it is now. Returns the
    // one really asked for, within what the sensor can.
    double fix(double light);

private:
    class System;
    std::unique_ptr<System> m_system;
};
