// When the light meter's camera runs (platform/fixed_camera.h), with a camera made up in place of
// the phone's and an app that is where the test says. Runs with the build: a failure fails it.
#include "camera_app.h"
#include "camera_device.h"
#include "fixed_camera.h"

#include <QGuiApplication>
#include <cstdio>

using namespace PhoneCamera;

namespace {

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL fixed_camera: %s\n", what);
        failures++;
    }
}

// What the made-up cameras were told, and what the newest calls.
struct Phone {
    CameraApp::Place place = CameraApp::Place::Front;
    int opened = 0;
    int open = 0;
    CameraDevice::OnPicture picture;
    CameraDevice::OnLost lost;
} phone;

void settle()
{
    for (int i = 0; i < 20; ++i) {
        QCoreApplication::processEvents(QEventLoop::AllEvents, 5);
    }
}

void sendPicture()
{
    phone.picture(1, {{}, QVideoFrame(QVideoFrameFormat(QSize(64, 48), QVideoFrameFormat::Format_NV12))});
    settle();
}

void loseCamera()
{
    phone.lost();
    settle();
}

void bringBack()
{
    phone.place = CameraApp::Place::Front;
    Q_EMIT qGuiApp->applicationStateChanged(Qt::ApplicationActive);
    settle();
}

// An open page whose camera sends pictures.
struct Page {
    Page()
    {
        phone = {};
        camera.setVideoSink(&sink);
        camera.open();
        settle();
    }

    QVideoSink sink;
    FixedCamera camera;
};

void openAndClose()
{
    Page page;
    check(phone.opened == 1 && phone.open == 1 && page.camera.error().isEmpty(), "it opens");
    sendPicture();
    check(page.sink.videoFrame().isValid(), "its picture is shown");

    page.camera.close();
    check(phone.open == 0 && !page.sink.videoFrame().isValid(), "closed it shows none");
    sendPicture();
    check(!page.sink.videoFrame().isValid(), "what it still sends is nobody's");
}

void lostInFront()
{
    Page page;
    sendPicture();
    loseCamera();
    check(phone.opened == 2 && phone.open == 1 && page.camera.error().isEmpty(), "one that ran starts again");
    loseCamera();
    check(phone.open == 0 && !page.camera.error().isEmpty(), "one that never sent a picture is told");

    page.camera.relock();
    settle();
    check(phone.opened == 3 && page.camera.error().isEmpty(), "asked for again it tries anew");
}

// Behind another app nobody looks: an error there only flashed up on the way back.
void lostOutOfSight()
{
    Page page;
    sendPicture();
    phone.place = CameraApp::Place::Away;
    loseCamera();
    check(phone.open == 0 && page.camera.error().isEmpty(), "lost while away it says nothing");
    bringBack();
    check(phone.open == 1 && page.camera.error().isEmpty(), "and is back with the app");
}

} // namespace

// Where the app is, in place of the library's own.
namespace PhoneCamera::CameraApp {

Place place()
{
    return phone.place;
}

void keep(Display) { }

} // namespace PhoneCamera::CameraApp

QString outboxFolder()
{
    return {};
}

class CameraDevice::System
{
};

CameraDevice::CameraDevice()
{
    ++phone.open;
}

CameraDevice::~CameraDevice()
{
    --phone.open;
}

bool CameraDevice::available()
{
    return true;
}

bool CameraDevice::open(int, OnPicture picture, OnExposure, OnLost lost)
{
    ++phone.opened;
    phone.picture = std::move(picture);
    phone.lost = std::move(lost);
    return true;
}

void CameraDevice::automatic() { }
void CameraDevice::grid(Grid) { }

double CameraDevice::fix(double light)
{
    return light;
}

int main(int argc, char **argv)
{
    qputenv("QT_QPA_PLATFORM", "offscreen");
    const QGuiApplication app(argc, argv);
    openAndClose();
    lostInFront();
    lostOutOfSight();

    return failures == 0 ? 0 : 1;
}
