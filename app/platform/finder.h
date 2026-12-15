#pragma once

#include "camera_hold.h"
#include "finder_device.h"
#include "lens_choice.h"

#include <QImage>
#include <QObject>
#include <QRectF>
#include <QPointer>
#include <QString>
#include <QVariantMap>
#include <QVideoSink>
#include <QtQml/qqmlregistration.h>
#include <memory>

// The Sucher's camera (E-30): shows what a lens of a focal length shows on the project's camera
// format, with whichever of the phone's lenses comes nearest, and keeps a still as seen with its
// bands. The same on every system; what differs is behind `FinderDevice`. Knows no module.
//
//   page: setFormat(w, h), setFocal(mm) ─► LensChoice ─► FinderDevice (camera, zoom)
//         VideoOutput.videoSink ◄── pictures, turned with the screen
//         keep(grab, top, bottom, look) ─► StillBands ─► JPEG in the outbox
class Finder : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON

    Q_PROPERTY(bool available READ available CONSTANT)
    Q_PROPERTY(bool hasPreview READ available CONSTANT)
    Q_PROPERTY(double focal READ focal NOTIFY focalChanged)
    Q_PROPERTY(int reach READ reach NOTIFY focalChanged)
    Q_PROPERTY(bool ready READ ready NOTIFY readyChanged)
    Q_PROPERTY(QVideoSink *videoSink READ videoSink WRITE setVideoSink)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)

public:
    // How near the focal length asked for came: `Reach` of `LensChoice::Choice`.
    enum Reach { Within, TooWide, TooLong };
    Q_ENUM(Reach)

    explicit Finder(QObject *parent = nullptr);
    ~Finder() override;

    // A back camera to show.
    bool available() const;
    // The focal length shown, in mm on the format: the one asked for, or as near as the phone
    // comes.
    double focal() const;
    int reach() const;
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
    Q_INVOKABLE void setFocal(double mm);
    // Writes `picture` (as the page shows it), cut to `crop` (its share of the picture, 0 to 1;
    // the frame lines' inside) with a band for `top` and `bottom` into the outbox as a JPEG; its
    // name, empty when that failed. `look`: {family, ink, ground}.
    Q_INVOKABLE QString keep(const QImage &picture, const QRectF &crop, const QString &top,
                             const QString &bottom, const QVariantMap &look);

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
    void show(QVideoFrame frame);
    const LensChoice::Camera *camera(const std::string &id) const;

    std::unique_ptr<FinderDevice> m_device;
    std::vector<LensChoice::Camera> m_cameras;
    LensChoice::Format m_format;
    std::string m_open;
    QPointer<QVideoSink> m_sink;
    QString m_error;
    double m_wanted = 0;
    double m_focal = 0;
    Reach m_reach = Within;
    // Counts the starts: what an earlier camera still sends is dropped.
    int m_run = 0;
    bool m_wish = false;
    bool m_granted = false;
    bool m_running = false;
    bool m_ready = false;
    CameraHold::Backlog m_backlog;
};
