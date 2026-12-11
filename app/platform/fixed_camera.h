#pragma once

#include <QImage>
#include <QObject>
#include <QPointer>
#include <QString>
#include <QVideoSink>
#include <QtQml/qqmlregistration.h>
#include <map>
#include <memory>
#include <vector>

// The back camera as a light meter: exposure, gain and white balance stand still and the tone curve
// is straight, so twice the light is twice the number. Qt Multimedia cannot hold them on Android, so
// this talks to the system's camera itself (NDK, camera2). It knows no module: a page gets a coarse
// grid of each picture and hands it to the bridge.
//
//   open() ─► settle ─► aim ─► half ─► back ─► run
//             auto      fixed, until     one stop less:     frame(json) five times a second
//             exposure  the picture      response(full,
//                       is well lit      half)
//
// The grid comes as the sensor sees it, which is upright when the phone lies on its left side; a page
// in portrait turns its content.
class FixedCamera : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(bool available READ available CONSTANT)
    Q_PROPERTY(bool hasPreview READ available CONSTANT)
    Q_PROPERTY(bool locked READ locked NOTIFY lockedChanged)
    Q_PROPERTY(QVideoSink *videoSink READ videoSink WRITE setVideoSink)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)

public:
    explicit FixedCamera(QObject *parent = nullptr);
    ~FixedCamera() override;

    // A camera this can hold: on a phone.
    bool available() const;
    // The exposure is found and fixed; `frame` comes.
    bool locked() const;
    // The catalogue key of why it does not work, empty while it does.
    QString error() const;
    QVideoSink *videoSink() const;
    void setVideoSink(QVideoSink *sink);

    // Asks for the permission, starts the camera and finds the exposure. Called by the tap that opens
    // the page (see Capture::openCamera). The screen stays on until close().
    Q_INVOKABLE void open();
    Q_INVOKABLE void close();
    // Finds the exposure again, for another picture or other light.
    Q_INVOKABLE void relock();
    // Writes the last picture as a JPEG into the outbox; its name, empty without a picture.
    Q_INVOKABLE QString takePicture();

Q_SIGNALS:
    // JSON {columns, exposure, cells}: `exposure` in ms times ISO, `cells` the means of an even
    // grid, row by row, each Y, Cb, Cr.
    void frame(const QString &json);
    // Two frames of the same picture, the second with less exposure.
    void response(const QString &full, const QString &half);
    void lockedChanged();
    void errorChanged();

private:
    class Device;

    // What the sensor did for a picture.
    struct Exposure {
        double ms = 0;
        double iso = 0;
        bool settled = false;

        double light() const { return ms * iso; }
    };
    struct Picture {
        std::vector<double> cells;
        QImage image;
    };
    enum class Phase { Off, Settle, Aim, Full, Half, Run };

    void start();
    void stop();
    void fail(const char *key);
    void lose();
    void setLocked(bool locked);
    void ask(double light);
    void enter(Phase phase);
    void onPicture(qint64 time, Picture picture);
    void onExposure(qint64 time, Exposure exposure);
    void join(qint64 time);
    void take(const Picture &picture, const Exposure &exposure);
    void settle(const Exposure &exposure);
    bool asked(const Exposure &exposure);
    double peak() const;
    void run(const Picture &picture, const Exposure &exposure);
    void aim(double peak);
    bool gather(const Picture &picture, const Exposure &exposure, int frames);
    QString json() const;

    std::unique_ptr<Device> m_device;
    QPointer<QVideoSink> m_sink;
    QImage m_last;
    QString m_error;
    // Counts the starts: what an earlier camera still sends is dropped.
    int m_run = 0;
    bool m_wanted = false;
    bool m_locked = false;
    bool m_granted = false;
    Phase m_phase = Phase::Off;
    // Frames since the phase began, and since the last exposure was asked for.
    int m_frames = 0;
    int m_tries = 0;
    double m_asked = 0;
    // The frames gathered for the next answer.
    std::vector<double> m_sum;
    int m_count = 0;
    double m_light = 0;
    qint64 m_since = 0;
    QString m_full;
    // A picture and what the sensor did for it come apart, in either order, under one time.
    std::map<qint64, Picture> m_pictures;
    std::map<qint64, Exposure> m_exposures;
};
