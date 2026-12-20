#pragma once

#include <QByteArray>
#include <QVideoFrame>
#include <functional>
#include <memory>

// The system's back camera for photos: pictures for the screen, and a JPEG when asked. On Android
// only (NDK, camera2). Qt Multimedia's camera asks for three streams at once, one of them of
// 12 MP, and opens the front camera too; that took so much memory that the system ended the app
// (Pixel 4, 20.12.2026).
class PhotoCamera
{
public:
    // All on threads of the system.
    struct Events {
        // Its rotation holds how the sensor is turned in the phone.
        std::function<void(QVideoFrame)> picture;
        std::function<void(QByteArray jpeg)> photo;
        // The system took the camera, or it does not start or takes no photo.
        std::function<void()> lost;
    };

    PhotoCamera();
    ~PhotoCamera();

    // A camera to take photos with: on a phone.
    static bool available();

    // Pictures at least `rows` high, if the camera has them; false without a camera.
    bool open(int rows, Events events);
    // A photo with the picture turned by `turn` degrees to stand upright.
    void shoot(int turn);

private:
    class System;
    std::unique_ptr<System> m_system;
};
