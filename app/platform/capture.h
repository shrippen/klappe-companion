#pragma once

#include "camera_turn.h"

#include <QHash>
#include <QJsonObject>
#include <QObject>
#include <QPointer>
#include <QString>
#include <QTimer>
#include <QVideoSink>
#include <QtQml/qqmlregistration.h>
#include <memory>

class QCamera;
class QImageCapture;
class QMediaCaptureSession;
class QMediaRecorder;
class QAudioInput;

// The camera, the microphone and the position, for the photo and voice note of a take or splat.
// It writes each capture as a file into the outbox and tells the page its name; the page hands
// the name to the bridge (resize, EXIF and keeping are the session's). Knows no module.
//
//   page: VideoOutput.videoSink ──► videoSink        photoTaken(file, meta) ──► page
//         openCamera() / takePhoto()                 voiceTaken(file)       ──► page
//         startVoice() / stopVoice()                 failed(key)            ──► page
//
// Qt Multimedia's Android backend does the work (QT_MEDIA_BACKEND=android, main.cpp).
class Capture : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(bool canCapture READ canCapture CONSTANT)
    Q_PROPERTY(bool hasPreview READ canCapture CONSTANT)
    Q_PROPERTY(int voiceMaxSeconds READ voiceMaxSeconds CONSTANT)
    Q_PROPERTY(bool recording READ recording NOTIFY recordingChanged)
    Q_PROPERTY(QString voiceOwner READ voiceOwner NOTIFY recordingChanged)
    Q_PROPERTY(int seconds READ seconds NOTIFY secondsChanged)
    Q_PROPERTY(bool cameraReady READ cameraReady NOTIFY cameraReadyChanged)
    Q_PROPERTY(QVideoSink *videoSink READ videoSink WRITE setVideoSink)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)
    Q_PROPERTY(double zoom READ zoom NOTIFY zoomChanged)
    Q_PROPERTY(double zoomMin READ zoomMin NOTIFY zoomChanged)
    Q_PROPERTY(double zoomMax READ zoomMax NOTIFY zoomChanged)

public:
    explicit Capture(QObject *parent = nullptr);
    ~Capture() override;

    // A camera and microphone to use: on a phone. The desktop picks a file instead.
    bool canCapture() const;
    bool recording() const;
    // Whom the running voice note is for: the opaque `owner` of startVoice(), empty when none.
    QString voiceOwner() const;
    // The longest voice note; the recording stops by itself there.
    int voiceMaxSeconds() const;
    // How long the voice note runs, in seconds.
    int seconds() const;
    // The preview shows frames; the shutter works.
    bool cameraReady() const;

    // The catalogue key of why the camera does not work, empty while it does. A page opened
    // after the failure still reads it.
    QString error() const;

    QVideoSink *videoSink() const;

    // The zoom of the running camera (1: the main lens as it is) and what it allows. A crop of the
    // main lens: Qt sets the crop, not Android's zoom ratio, so a tele lens is not used. 1 until
    // the camera runs.
    double zoom() const;
    double zoomMin() const;
    double zoomMax() const;
    // Kept for this opening of the camera; openCamera() starts again at 1.
    Q_INVOKABLE void setZoom(double zoom);
    void setVideoSink(QVideoSink *sink);

    // Asks for the camera (and the position, for the EXIF), then starts the preview. Called by
    // the tap that opens the camera page, not by the page: a request made while the page is made
    // is refused when an accessibility service is on (Qt's deadlock guard).
    // `owner` (opaque, a take or splat) comes back with the photo.
    Q_INVOKABLE void openCamera(const QString &owner);
    // The same for the viewfinder: no photo, so no position is asked.
    Q_INVOKABLE void openFinder();
    Q_INVOKABLE void closeCamera();

    // Takes the photo into the outbox, for the owner given to openCamera() now; answers with
    // photoTaken.
    // The number of the capture: photoTaken brings it back, so a page knows its own photo.
    Q_INVOKABLE int takePhoto();

    // Records a voice note into the outbox until stopVoice() or two minutes; answers with
    // voiceTaken, with `owner` (opaque) as given, also when the page that asked is gone. One at a
    // time: a start while one is asked for or running is ignored; stopVoice() also cancels a
    // start that still waits for the permission.
    Q_INVOKABLE void startVoice(const QString &owner);
    Q_INVOKABLE void stopVoice();

Q_SIGNALS:
    // `meta` is JSON for the bridge: make, model and, with a fix, lat and lon.
    void photoTaken(const QString &file, const QString &meta, const QString &owner, int request);
    // A photo asked for will not come (the app left right after the shutter).
    void photoLost(const QString &owner);
    void voiceTaken(const QString &file, const QString &owner);
    // A catalogue key of the text to show.
    void failed(const QString &key);
    void recordingChanged();
    void secondsChanged();
    void cameraReadyChanged();
    void errorChanged();
    void zoomChanged();

private:
    // Whether the position is asked for the photo's EXIF.
    enum class Position { Ask, Skip };

    void open(const QString &owner, Position position);
    void ensureSession();
    void cameraFailed(const char *key);
    void startCamera();
    void follow(CameraTurn::Act act);
    void losePhoto(int request);
    void beginVoice();
    void endVoice();
    QString newFile(const char *stem, const char *ext);

    std::unique_ptr<QMediaCaptureSession> m_session;
    std::unique_ptr<QCamera> m_camera;
    std::unique_ptr<QImageCapture> m_image;
    std::unique_ptr<QMediaRecorder> m_recorder;
    std::unique_ptr<QAudioInput> m_audio;
    QPointer<QVideoSink> m_sink;
    QTimer m_clock;
    QString m_voiceFile;
    QString m_error;
    QString m_photoOwner;
    // Whom each capture in flight is for: back and another "Foto" may come before it is saved.
    QHash<int, QString> m_captureOwners;
    bool m_voiceWanted = false;
    // Permission requests started, so an older request's late answer is ignored.
    int m_voiceAsks = 0;
    int m_cameraAsks = 0;
    QString m_voiceOwner;
    QString m_voiceAsked;
    bool m_wanted = false;
    bool m_whereAsked = false;
    CameraTurn m_turn;
    // Runs out when a photo did not come.
    QTimer m_photoWait;
    int m_photoRequest = -1;
    QJsonObject m_meta;
    int m_seconds = 0;
    int m_count = 0;
    bool m_ready = false;
    double m_zoom = 1;
};
