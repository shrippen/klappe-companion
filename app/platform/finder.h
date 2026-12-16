#pragma once

#include "camera_hold.h"
#include "finder_device.h"
#include "lens_choice.h"
#include "sensor_light.h"

#include <QObject>
#include <QPointer>
#include <QString>
#include <QVideoSink>
#include <QtQml/qqmlregistration.h>
#include <memory>

// The Sucher's camera (E-30): shows what a lens of a focal length shows on the project's camera
// format, with whichever of the phone's lenses comes nearest. The same on every system; what differs is behind `FinderDevice`. Knows no module.
//
//   page: setFormat(w, h), setFocal(mm) ─► LensChoice ─► FinderDevice (camera, zoom)
//         VideoOutput.videoSink ◄── pictures, turned with the screen
class Finder : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON

    Q_PROPERTY(bool available READ available CONSTANT)
    Q_PROPERTY(bool hasPreview READ available CONSTANT)
    Q_PROPERTY(double focal READ focal NOTIFY focalChanged)
    Q_PROPERTY(double wanted READ wanted NOTIFY focalChanged)
    Q_PROPERTY(double widest READ widest NOTIFY focalChanged)
    Q_PROPERTY(int reach READ reach NOTIFY focalChanged)
    Q_PROPERTY(double share READ share NOTIFY focalChanged)
    Q_PROPERTY(double exposureReach READ exposureReach NOTIFY readyChanged)
    Q_PROPERTY(bool ready READ ready NOTIFY readyChanged)
    Q_PROPERTY(QVideoSink *videoSink READ videoSink WRITE setVideoSink)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)

public:
    // How near the focal length asked for came: `Reach` of `LensChoice::Choice`.
    enum Reach { Within, TooWide, TooLong };
    Q_ENUM(Reach)
    // Who chooses the exposure: the camera all the time, or it stands still (FinderDevice::Meter).
    enum Meter { Automatic, Held };
    Q_ENUM(Meter)

    explicit Finder(QObject *parent = nullptr);
    ~Finder() override;

    // A back camera to show.
    bool available() const;
    // The focal length shown, in mm on the format: the one asked for, or the phone's longest. Wider
    // than the phone's widest it is still the one asked for: the picture is shown smaller (`share`).
    double focal() const;
    // The one asked for; 0 before the first.
    double wanted() const;
    // The shortest the phone can show whole as it is held; 0 without a camera.
    double widest() const;
    int reach() const;
    // How much of the view asked for the picture fills, along an edge; 1 within the phone's reach.
    double share() const;
    // How many stops up and down the open camera can move its exposure; 0 without one.
    double exposureReach() const;
    // A picture came since the open.
    bool ready() const;
    // The catalogue key of why it does not work, empty while it does.
    QString error() const;

    QVideoSink *videoSink() const;
    void setVideoSink(QVideoSink *sink);

    // Asks for the permission and starts the camera; called by the tap that opens the page (see
    // Capture::openCamera).
    Q_INVOKABLE void open();
    Q_INVOKABLE void close();
    // The film camera's picture area, in mm.
    Q_INVOKABLE void setFormat(double widthMm, double heightMm);
    // The frame lines drawn in the picture, width to height; 0 without. The focal length is what
    // the film camera records in them (LensChoice::span).
    Q_INVOKABLE void setFrame(double ratio);
    Q_INVOKABLE void setFocal(double mm);
    // This phone's true focal length over the one it tells (matched beside a film camera).
    Q_INVOKABLE void setScale(double scale);
    // So many stops more or less light than the camera chose, and whether it goes on choosing.
    Q_INVOKABLE void setExposure(double stops, Meter meter);

Q_SIGNALS:
    void focalChanged();
    void readyChanged();
    void errorChanged();

private:
    void hold();
    void start();
    void stop();
    void fail(const char *key);
    void lose();
    void aim();
    void expose();
    void learn(const QVideoFrame &frame);
    LensChoice::Format filmed() const;
    void show(QVideoFrame frame);
    const LensChoice::Camera *camera(const std::string &id) const;

    std::unique_ptr<FinderDevice> m_device;
    std::vector<LensChoice::Camera> m_cameras;
    LensChoice::Format m_format;
    std::string m_open;
    QPointer<QVideoSink> m_sink;
    QString m_error;
    double m_frame = 0;
    LensChoice::Held m_held = LensChoice::Held::Lying;
    // The phone's picture, long to short side.
    double m_pictureRatio = 4.0 / 3;
    double m_scale = 1;
    double m_share = 1;
    double m_wanted = 0;
    // A page set the focal length: before, it is the main lens's own.
    bool m_chosen = false;
    double m_focal = 0;
    Reach m_reach = Within;
    // Counts the starts: what an earlier camera still sends is dropped.
    int m_run = 0;
    bool m_wish = false;
    bool m_granted = false;
    bool m_running = false;
    bool m_ready = false;
    double m_stops = 0;
    Meter m_meter = Automatic;
    // Of the open camera.
    Metering m_metering;
    CameraHold::Backlog m_backlog;
};
