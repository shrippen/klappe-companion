#include "capture.h"

#include "paths.h"

#include <QAudioInput>
#include <QCamera>
#include <QCoreApplication>
#include <QGuiApplication>
#include <functional>
#include <memory>
#include <QDateTime>
#include <QDir>
#include <QFileInfo>
#include <QImageCapture>
#include <QJsonDocument>
#include <QMediaCaptureSession>
#include <QMediaDevices>
#include <QMediaFormat>
#include <QMediaRecorder>
#include <QPermission>
#include <QSysInfo>
#include <QUrl>
#include <QVideoSink>

#ifdef Q_OS_ANDROID
#include <QJniEnvironment>
#include <QJniObject>
#endif

namespace {

constexpr int kVoiceMaxSeconds = 120;
constexpr int kVoiceBitRate = 48000;       // AAC mono: speech, about 350 kB a minute
constexpr int kVoiceSampleRate = 22050;
constexpr int kVoiceChannels = 1;
constexpr int kSecond = 1000;
constexpr int kNoRequest = -1;
constexpr int kPermissionDelayMs = 500;
constexpr int kPermissionTries = 5;
constexpr auto kPhotoStem = "photo";
constexpr auto kVoiceStem = "voice";
constexpr auto kPhotoExt = "jpg";
constexpr auto kVoiceExt = "m4a";

constexpr auto kKeyCameraDenied = "ui.error.camera_denied";
constexpr auto kKeyMicDenied = "ui.error.mic_denied";
constexpr auto kKeyCameraFailed = "ui.error.camera_failed";
constexpr auto kKeyVoiceFailed = "ui.error.voice_failed";

#ifdef Q_OS_ANDROID
constexpr qint64 kFixMaxAgeMs = 30 * 60 * 1000;     // an older last known position is none
constexpr auto kProviders = {"gps", "fused", "network", "passive"};

// The newest last known position of the location manager's providers, as lat/lon in `meta`.
// QtPositioning is not in the Android kit, so this goes through JNI. No permission or no
// position: nothing is added (a photo without GPS is fine).
void addFix(QJsonObject &meta)
{
    const QJniObject context = QNativeInterface::QAndroidApplication::context();
    QJniEnvironment env;
    const QJniObject manager = context.callObjectMethod(
        "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;",
        QJniObject::fromString(QStringLiteral("location")).object<jstring>());
    if (!manager.isValid()) {
        return;
    }

    jlong newest = 0;
    QJniObject best;
    for (const char *name : kProviders) {
        const QJniObject loc = manager.callObjectMethod(
            "getLastKnownLocation", "(Ljava/lang/String;)Landroid/location/Location;",
            QJniObject::fromString(QLatin1String(name)).object<jstring>());
        if (env.checkAndClearExceptions() || !loc.isValid()) {
            continue;       // no permission, or no position from this provider
        }
        const jlong time = loc.callMethod<jlong>("getTime");
        if (time > newest) {
            newest = time;
            best = loc;
        }
    }

    const qint64 age = QDateTime::currentMSecsSinceEpoch() - newest;
    if (!best.isValid() || age > kFixMaxAgeMs) {
        return;
    }
    meta.insert(QStringLiteral("lat"), best.callMethod<jdouble>("getLatitude"));
    meta.insert(QStringLiteral("lon"), best.callMethod<jdouble>("getLongitude"));
}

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

// Asks for a permission and tells `done` whether it was granted. A refusal that came without a
// dialog (the app never lost the focus) was Qt's own: it refuses a request, as "denied", while an
// accessibility service (KDE Connect on the owner's phone) holds its lock on the screen change.
// That is asked again, a few times.
template<typename Permission>
void ask(QObject *context, const Permission &permission, std::function<void(bool)> done, int attempt = 0)
{
    auto dialog = std::make_shared<bool>(false);
    auto watch = QObject::connect(qGuiApp, &QGuiApplication::applicationStateChanged, context,
                                  [dialog](Qt::ApplicationState state) {
                                      if (state != Qt::ApplicationActive) {
                                          *dialog = true;
                                      }
                                  });

    qApp->requestPermission(permission, context, [=](const QPermission &answer) {
        QObject::disconnect(watch);
        if (answer.status() == Qt::PermissionStatus::Granted) {
            done(true);
            return;
        }
        if (*dialog || attempt >= kPermissionTries) {
            done(false);
            return;
        }
        QTimer::singleShot(kPermissionDelayMs, context, [=] { ask(context, permission, done, attempt + 1); });
    });
}

QCameraDevice backCamera()
{
    const auto devices = QMediaDevices::videoInputs();
    for (const QCameraDevice &device : devices) {
        if (device.position() == QCameraDevice::BackFace) {
            return device;
        }
    }
    return QMediaDevices::defaultVideoInput();
}

} // namespace

Capture::Capture(QObject *parent)
    : QObject(parent)
{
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
    return m_ready;
}

QVideoSink *Capture::videoSink() const
{
    return m_sink;
}

void Capture::setVideoSink(QVideoSink *sink)
{
    m_sink = sink;
    if (m_session) {
        m_session->setVideoSink(sink);
    }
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
    m_session->setVideoSink(m_sink);
}

QString Capture::error() const
{
    return m_error;
}

void Capture::cameraFailed(const char *key)
{
    m_error = QLatin1String(key);
    Q_EMIT errorChanged();
    Q_EMIT failed(m_error);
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
    m_error.clear();
    m_photoOwner = owner;
    m_wanted = true;
    m_closeAfter = false;
    Q_EMIT errorChanged();

    // Back and open again while asking: only the newest request's answer counts.
    const int asked = ++m_cameraAsks;
    ask(this, QCameraPermission{}, [this, asked](bool granted) {
        // Back before the answer came (the request may be asked again for a while): no camera.
        if (!m_wanted || asked != m_cameraAsks) {
            return;
        }
        if (!granted) {
            cameraFailed(kKeyCameraDenied);
            return;
        }
        startCamera();

        // The position is for the EXIF only: its refusal is no failure. Asked after the camera,
        // one request at a time.
        QLocationPermission where;
        where.setAccuracy(QLocationPermission::Precise);
        qApp->requestPermission(where, this, [](const QPermission &) {});
    });
}

void Capture::startCamera()
{
    ensureSession();
    if (!m_camera) {
        m_camera = std::make_unique<QCamera>(backCamera());
        m_image = std::make_unique<QImageCapture>();
        m_session->setCamera(m_camera.get());
        m_session->setImageCapture(m_image.get());

        connect(m_camera.get(), &QCamera::errorOccurred, this,
                [this] { cameraFailed(kKeyCameraFailed); });
        connect(m_camera.get(), &QCamera::activeChanged, this, [this] {
            m_ready = m_camera->isActive();
            Q_EMIT cameraReadyChanged();
        });
        connect(m_image.get(), &QImageCapture::errorOccurred, this, [this](int id) {
            m_captureOwners.remove(id);
            m_capturing = false;
            cameraFailed(kKeyCameraFailed);
            finishClose();
        });
        connect(m_image.get(), &QImageCapture::imageSaved, this,
                [this](int id, const QString &path) {
                    QJsonObject meta = m_meta;
#ifdef Q_OS_ANDROID
                    addFix(meta);
#endif
                    m_capturing = false;
                    Q_EMIT photoTaken(QFileInfo(path).fileName(),
                                      QString::fromUtf8(QJsonDocument(meta).toJson(QJsonDocument::Compact)),
                                      m_captureOwners.take(id), id);
                    finishClose();
                });
    }
    m_meta = deviceMeta();
    m_camera->start();
}

// Back from the camera page: the camera stops, but not before a photo that was just taken is
// written (back right after the shutter must not lose it).
void Capture::closeCamera()
{
    m_wanted = false;
    m_closeAfter = true;
    finishClose();
}

void Capture::finishClose()
{
    if (m_capturing || !m_closeAfter) {
        return;
    }
    m_closeAfter = false;
    if (m_camera) {
        m_camera->stop();
    }
}

int Capture::takePhoto()
{
    if (!m_image || !m_ready) {
        return kNoRequest;
    }
    const QString name = newFile(kPhotoStem, kPhotoExt);
    m_capturing = true;
    const int id = m_image->captureToFile(outboxFolder() + QLatin1Char('/') + name);
    m_captureOwners.insert(id, m_photoOwner);
    return id;
}

void Capture::startVoice(const QString &owner)
{
    if (recording() || m_voiceWanted) {
        return;
    }
    m_voiceWanted = true;
    m_voiceAsked = owner;

    // Stop and start again while asking: only the newest request's answer counts.
    const int asked = ++m_voiceAsks;
    ask(this, QMicrophonePermission{}, [this, asked](bool granted) {
        // Stopped before the answer came (the request may be asked again for a while): no note.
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
