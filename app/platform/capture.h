#pragma once

#include "camera_hold.h"
#include "photo_camera.h"
#include "photo_turn.h"

#include <QElapsedTimer>
#include <QObject>
#include <QPointer>
#include <QString>
#include <QTimer>
#include <QVideoSink>
#include <QtQml/qqmlregistration.h>
#include <memory>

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
// The photo's camera is `PhotoCamera` (camera2); the voice note is Qt Multimedia's Android backend
// (QT_MEDIA_BACKEND=android, main.cpp).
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
    Q_PROPERTY(bool photoWaiting READ photoWaiting NOTIFY photoWaitingChanged)
    Q_PROPERTY(QVideoSink *videoSink READ videoSink WRITE setVideoSink)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)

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
    // A photo is on its way; until it is here or lost there is no other.
    bool photoWaiting() const;

    // The catalogue key of why the camera does not work, empty while it does. A page opened
    // after the failure still reads it.
    QString error() const;

    QVideoSink *videoSink() const;
    void setVideoSink(QVideoSink *sink);

    // Asks for the camera (and the position, for the EXIF), then starts the preview. Called by
    // the tap that opens the camera page.
    // `owner` (opaque, a take or splat) comes back with the photo.
    Q_INVOKABLE void openCamera(const QString &owner);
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
    void photoWaitingChanged();
    void errorChanged();

private:
    void ensureSession();
    void cameraFailed(const char *key);
    void hold();
    void startCamera();
    void stopCamera();
    void restart();
    void show(QVideoFrame frame);
    void keepPhoto(const QByteArray &jpeg);
    void beginVoice();
    void endVoice();
    QString newFile(const char *stem, const char *ext);

    std::unique_ptr<QMediaCaptureSession> m_session;
    std::unique_ptr<QMediaRecorder> m_recorder;
    std::unique_ptr<QAudioInput> m_audio;
    QPointer<QVideoSink> m_sink;
    QTimer m_clock;
    // From the tap to the recorder running: `timing voice:start <ms>` (NF-08, logcat).
    QElapsedTimer m_voiceStart;
    QString m_voiceFile;
    QString m_error;
    QString m_photoOwner;
    bool m_voiceWanted = false;
    // Permission requests started, so an older request's late answer is ignored.
    int m_voiceAsks = 0;
    int m_cameraAsks = 0;
    QString m_voiceOwner;
    QString m_voiceAsked;
    bool m_whereAsked = false;
    // The camera's permission.
    bool m_granted = false;
    PhotoTurn m_turn;
    // Runs out when a photo did not come.
    QTimer m_photoWait;
    int m_requests = 0;
    // Counts the starts of the camera: what an earlier one still sends is dropped.
    int m_run = 0;
    // The degrees the open camera's sensor is turned in the phone.
    int m_sensorTurn = 0;
    CameraHold::Backlog m_backlog;
    int m_seconds = 0;
    int m_count = 0;
    bool m_ready = false;
    // Last: it stops its threads first.
    std::unique_ptr<PhotoCamera> m_camera;
};
