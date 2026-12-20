#include "capture.h"

#include "paths.h"
#include "permission.h"
#include "position.h"

#include <QAudioInput>
#include <memory>
#include <QDateTime>
#include <QDebug>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMediaCaptureSession>
#include <QMediaFormat>
#include <QMediaRecorder>
#include <QSysInfo>
#include <QUrl>
#include <QVideoSink>

#ifdef Q_OS_ANDROID
#include <QJniObject>
#endif

using PhoneCamera::LiveCamera;

namespace {

constexpr int kVoiceMaxSeconds = 120;
constexpr int kVoiceBitRate = 48000;       // AAC mono: speech, about 350 kB a minute
constexpr int kVoiceSampleRate = 22050;
constexpr int kVoiceChannels = 1;
constexpr int kSecond = 1000;
constexpr int kNoRequest = -1;
// A kept photo is at most 2048 pixels long (PHOTO_LONG_SIDE, crates/services/src/vfx/photo.rs);
// more would only cost memory.
constexpr int kPhotoRows = 1536;
constexpr qint64 kFixMaxAgeMs = 30 * 60 * 1000;     // an older last known position is none
constexpr auto kPhotoStem = "photo";
constexpr auto kVoiceStem = "voice";
constexpr auto kPhotoExt = "jpg";
constexpr auto kVoiceExt = "m4a";

constexpr auto kKeyCameraDenied = "ui.error.camera_denied";
constexpr auto kKeyMicDenied = "ui.error.mic_denied";
constexpr auto kKeyCameraFailed = "ui.error.camera_failed";
constexpr auto kKeyVoiceFailed = "ui.error.voice_failed";

#ifdef Q_OS_ANDROID
QString buildField(const char *name)
{
    return QJniObject::getStaticObjectField("android/os/Build", name, "Ljava/lang/String;").toString();
}
#endif

// The device for the EXIF: Make and Model.
QJsonObject deviceMeta()
{
    QJsonObject meta;
#ifdef Q_OS_ANDROID
    meta.insert(QStringLiteral("make"), buildField("MANUFACTURER"));
    meta.insert(QStringLiteral("model"), buildField("MODEL"));
#endif
    return meta;
}

} // namespace

Capture::Capture(QObject *parent)
    : QObject(parent)
{
    m_camera.setPhotoRows(kPhotoRows);
    connect(&m_camera, &LiveCamera::readyChanged, this, &Capture::cameraReadyChanged);
    connect(&m_camera, &LiveCamera::errorChanged, this, [this] { cameraChanged(); });
    connect(&m_camera, &LiveCamera::answered, this, [this](bool granted) {
        if (granted) {
            askWhere();
        }
    });
    connect(&m_camera, &LiveCamera::photoTaken, this, [this](const QByteArray &jpeg) { keepPhoto(jpeg); });
    connect(&m_camera, &LiveCamera::photoLost, this, [this] { losePhoto(); });
    m_clock.setInterval(kSecond);
    connect(&m_clock, &QTimer::timeout, this, [this] {
        ++m_seconds;
        Q_EMIT secondsChanged();
        if (m_seconds >= kVoiceMaxSeconds) {
            stopVoice();
        }
    });
}

Capture::~Capture() = default;

bool Capture::canCapture() const
{
#ifdef Q_OS_ANDROID
    return true;
#else
    return false;
#endif
}

bool Capture::recording() const
{
    return m_recorder && m_recorder->recorderState() == QMediaRecorder::RecordingState;
}

int Capture::seconds() const
{
    return m_seconds;
}

bool Capture::cameraReady() const
{
    return m_camera.ready();
}

bool Capture::photoWaiting() const
{
    return m_turn.waiting();
}

QVideoSink *Capture::videoSink() const
{
    return m_camera.videoSink();
}

void Capture::setVideoSink(QVideoSink *sink)
{
    m_camera.setVideoSink(sink);
}

QString Capture::newFile(const char *stem, const char *ext)
{
    QDir().mkpath(outboxFolder());
    const QString name = QStringLiteral("%1-%2-%3.%4")
                             .arg(QLatin1String(stem))
                             .arg(QDateTime::currentMSecsSinceEpoch())
                             .arg(++m_count)
                             .arg(QLatin1String(ext));
    return name;
}

void Capture::ensureSession()
{
    if (m_session) {
        return;
    }
    m_session = std::make_unique<QMediaCaptureSession>();
}

QString Capture::error() const
{
    return m_error;
}

void Capture::cameraChanged()
{
    const auto error = m_camera.error();
    m_error = error == LiveCamera::NoError ? QString()
        : QLatin1String(error == LiveCamera::Denied ? kKeyCameraDenied : kKeyCameraFailed);
    Q_EMIT errorChanged();
    if (!m_error.isEmpty()) {
        Q_EMIT failed(m_error);
    }
}

QString Capture::voiceOwner() const
{
    return m_voiceOwner;
}

int Capture::voiceMaxSeconds() const
{
    return kVoiceMaxSeconds;
}

void Capture::openCamera(const QString &owner)
{
    if (!canCapture()) {
        return;
    }
    m_photoOwner = owner;
    m_turn.open();
    m_camera.setActive(true);
}

// The position is for the EXIF only: its refusal is no failure. Asked after the camera, one request
// at a time, and once a run: each request takes the app to the back for a moment, even one Android
// refuses by itself, and the camera starts again then.
void Capture::askWhere()
{
    if (std::exchange(m_whereAsked, true)) {
        return;
    }
    QLocationPermission where;
    where.setAccuracy(QLocationPermission::Precise);
    PhoneCamera::ask(this, where, [](bool) {});
}

// Back from the camera page: the camera stops, but not before a photo that was just taken is
// there (back right after the shutter must not lose it).
void Capture::closeCamera()
{
    if (m_turn.close() == PhotoTurn::Camera::Stop) {
        m_camera.setActive(false);
    }
}

int Capture::takePhoto()
{
    if (m_turn.waiting() || !m_camera.takePhoto()) {
        Q_EMIT photoLost(m_photoOwner);
        return kNoRequest;
    }
    const int request = ++m_requests;
    m_turn.asked({request, m_photoOwner, newFile(kPhotoStem, kPhotoExt)});
    Q_EMIT photoWaitingChanged();
    return request;
}

// The page may be gone since: then the camera has nothing left to wait for.
void Capture::losePhoto()
{
    const auto photo = m_turn.lost();
    if (!m_turn.wanted()) {
        m_camera.setActive(false);
    }
    if (photo) {
        Q_EMIT photoWaitingChanged();
        Q_EMIT photoLost(photo->owner);
    }
}

void Capture::keepPhoto(const QByteArray &jpeg)
{
    if (!m_turn.waiting()) {
        return;
    }
    const auto [photo, camera] = m_turn.came();
    Q_EMIT photoWaitingChanged();

    QFile file(outboxFolder() + QLatin1Char('/') + photo.file);
    if (file.open(QIODevice::WriteOnly) && file.write(jpeg) == jpeg.size() && file.flush()) {
        file.close();
        QJsonObject meta = deviceMeta();
        // No permission or no position: a photo without GPS is fine.
        if (const auto fix = lastFix(kFixMaxAgeMs)) {
            meta.insert(QStringLiteral("lat"), fix->lat);
            meta.insert(QStringLiteral("lon"), fix->lon);
        }
        Q_EMIT photoTaken(photo.file, QString::fromUtf8(QJsonDocument(meta).toJson(QJsonDocument::Compact)),
                          photo.owner, photo.request);
    } else {
        file.remove();
        Q_EMIT photoLost(photo.owner);
    }

    if (camera == PhotoTurn::Camera::Stop) {
        m_camera.setActive(false);
    }
}

void Capture::startVoice(const QString &owner)
{
    if (recording() || m_voiceWanted) {
        return;
    }
    m_voiceWanted = true;
    m_voiceAsked = owner;
    m_voiceStart.start();

    // Stop and start again while asking: only the newest request's answer counts.
    const int asked = ++m_voiceAsks;
    PhoneCamera::ask(this, QMicrophonePermission{}, [this, asked](bool granted) {
        // Stopped before the answer came: no note.
        if (!m_voiceWanted || asked != m_voiceAsks) {
            return;
        }
        if (!granted) {
            m_voiceWanted = false;
            Q_EMIT failed(QLatin1String(kKeyMicDenied));
            return;
        }
        beginVoice();
    });
}

void Capture::beginVoice()
{
    ensureSession();
    if (!m_recorder) {
        m_audio = std::make_unique<QAudioInput>();
        m_recorder = std::make_unique<QMediaRecorder>();
        m_session->setAudioInput(m_audio.get());
        m_session->setRecorder(m_recorder.get());

        QMediaFormat format(QMediaFormat::MPEG4);
        format.setAudioCodec(QMediaFormat::AudioCodec::AAC);
        m_recorder->setMediaFormat(format);
        m_recorder->setEncodingMode(QMediaRecorder::ConstantBitRateEncoding);
        m_recorder->setAudioBitRate(kVoiceBitRate);
        m_recorder->setAudioSampleRate(kVoiceSampleRate);
        m_recorder->setAudioChannelCount(kVoiceChannels);

        // An error tells `failed` and nothing else: the file the recorder may still close is not
        // a note (voiceTaken must not follow).
        connect(m_recorder.get(), &QMediaRecorder::errorOccurred, this, [this] {
            m_clock.stop();
            m_voiceWanted = false;
            m_voiceFile.clear();
            m_voiceOwner.clear();
            Q_EMIT recordingChanged();
            Q_EMIT failed(QLatin1String(kKeyVoiceFailed));
        });
        connect(m_recorder.get(), &QMediaRecorder::recorderStateChanged, this,
                [this](QMediaRecorder::RecorderState state) {
                    if (state == QMediaRecorder::RecordingState && m_voiceStart.isValid()) {
                        qInfo().noquote() << "timing voice:start" << m_voiceStart.elapsed();
                        m_voiceStart.invalidate();
                    }
                    Q_EMIT recordingChanged();
                    if (state == QMediaRecorder::StoppedState) {
                        endVoice();
                    }
                });
    }

    m_voiceOwner = m_voiceAsked;
    m_voiceFile = newFile(kVoiceStem, kVoiceExt);
    m_recorder->setOutputLocation(QUrl::fromLocalFile(outboxFolder() + QLatin1Char('/') + m_voiceFile));
    m_seconds = 0;
    Q_EMIT secondsChanged();
    m_recorder->record();
    m_clock.start();
}

void Capture::stopVoice()
{
    m_voiceWanted = false;
    if (!recording()) {
        return;
    }
    m_clock.stop();
    m_recorder->stop();
}

// The recorder has written the file: whoever listens takes it (the page may be gone).
void Capture::endVoice()
{
    m_voiceWanted = false;
    const QString file = std::exchange(m_voiceFile, QString());
    const QString owner = std::exchange(m_voiceOwner, QString());
    if (file.isEmpty()) {
        return;
    }
    Q_EMIT recordingChanged();
    const QFileInfo info(outboxFolder() + QLatin1Char('/') + file);
    if (!info.exists() || info.size() == 0) {
        Q_EMIT failed(QLatin1String(kKeyVoiceFailed));
        return;
    }
    Q_EMIT voiceTaken(file, owner);
}
