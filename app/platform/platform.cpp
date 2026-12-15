#include "platform.h"

#include "paths.h"
#include "still_bands.h"

#include <QDateTime>
#include <QDesktopServices>
#include <QDir>
#include <QFile>
#include <QLocale>
#include <QNetworkInformation>
#include <QSaveFile>
#include <QSettings>
#include <QStandardPaths>
#include <QSysInfo>
#include <qt6keychain/keychain.h>

#ifdef Q_OS_ANDROID
#include <QCoreApplication>
#include <QJniEnvironment>
#include <QJniObject>
#else
#include <QSslCertificate>
#include <QSslConfiguration>
#endif

namespace {

#ifdef Q_OS_ANDROID
// One stroke of the motor: which (android.os.VibrationEffect.Composition), how strong (0 to 1) and
// how long after the one before.
struct Stroke {
    jint primitive;
    jfloat scale;
    jint delayMs;
};
constexpr jint kClick = 1;
constexpr jint kTick = 7;
constexpr jint kLowTick = 8;

// How each touch feels, like a machine's ring (owner, 15.12.2026):
//
//   Grain    ·      the ring runs: barely there
//   Detent   |      it falls into an option: one crisp click
//   Stop     ▌▖     it hits its end: a dull knock that bounces once
//   Shutter  | ·    the release, and the shutter falling shut
QList<Stroke> strokes(Platform::Touch touch)
{
    switch (touch) {
    case Platform::Touch::Grain:
        return {{kTick, 0.35F, 0}};
    case Platform::Touch::Detent:
        return {{kClick, 0.8F, 0}};
    case Platform::Touch::Stop:
        return {{kLowTick, 1.0F, 0}, {kLowTick, 0.5F, 45}};
    case Platform::Touch::Shutter:
        return {{kClick, 1.0F, 0}, {kTick, 0.6F, 60}};
    }
    return {};
}

// Plays the strokes on the motor itself; false where it cannot (an older Android, a simple motor).
// Marked as touch feedback, so the person's setting for it holds.
bool strike(Platform::Touch touch)
{
    constexpr int kSinceAndroid13 = 33;    // VibrationAttributes.createForUsage
    constexpr jint kUsageTouch = 18;
    if (QNativeInterface::QAndroidApplication::sdkVersion() < kSinceAndroid13) {
        return false;
    }

    const QJniObject context = QNativeInterface::QAndroidApplication::context();
    const QJniObject motor = context.callObjectMethod("getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;",
                                                      QJniObject::fromString(QStringLiteral("vibrator")).object<jstring>());
    const QJniObject composition = QJniObject::callStaticObjectMethod(
        "android/os/VibrationEffect", "startComposition", "()Landroid/os/VibrationEffect$Composition;");
    if (!motor.isValid() || !composition.isValid()) {
        return false;
    }

    QJniEnvironment env;
    for (const Stroke &stroke : strokes(touch)) {
        const jintArray one = env->NewIntArray(1);
        env->SetIntArrayRegion(one, 0, 1, &stroke.primitive);
        const bool can = motor.callMethod<jboolean>("areAllPrimitivesSupported", "([I)Z", one);
        env->DeleteLocalRef(one);
        if (!can) {
            return false;
        }
        composition.callObjectMethod("addPrimitive", "(IFI)Landroid/os/VibrationEffect$Composition;",
                                     stroke.primitive, stroke.scale, stroke.delayMs);
    }

    const QJniObject effect = composition.callObjectMethod("compose", "()Landroid/os/VibrationEffect;");
    const QJniObject usage = QJniObject::callStaticObjectMethod(
        "android/os/VibrationAttributes", "createForUsage", "(I)Landroid/os/VibrationAttributes;", kUsageTouch);
    motor.callMethod<void>("vibrate", "(Landroid/os/VibrationEffect;Landroid/os/VibrationAttributes;)V",
                           effect.object(), usage.object());

    return !env.checkAndClearExceptions();
}

// The phone's own tick of a view, where the motor takes no strokes. No grain: it would be as strong
// as a click.
void tickView(Platform::Touch touch)
{
    // android.view.HapticFeedbackConstants
    constexpr jint kLongPress = 0;
    constexpr jint kClockTick = 4;
    constexpr jint kConfirm = 16;    // since Android 11
    constexpr jint kReject = 17;     // since Android 11
    if (touch == Platform::Touch::Grain) {
        return;
    }

    const QJniObject activity = QNativeInterface::QAndroidApplication::context();
    const QJniObject window = activity.callObjectMethod("getWindow", "()Landroid/view/Window;");
    if (!window.isValid()) {
        return;
    }

    const jint kind = touch == Platform::Touch::Detent ? kClockTick : touch == Platform::Touch::Stop ? kReject : kConfirm;
    const QJniObject view = window.callObjectMethod("getDecorView", "()Landroid/view/View;");
    const auto tick = [&view](jint constant) {
        return view.callMethod<jboolean>("performHapticFeedback", "(I)Z", constant);
    };
    // An older Android does not know the newer ones.
    if (view.isValid() && !tick(kind) && kind != kClockTick) {
        tick(kLongPress);
    }
}
#endif

constexpr int kJpegQuality = 90;
constexpr auto kDataSub = "/data";
constexpr auto kOutboxSub = "/outbox";     // <cache-path> in android/res/xml/share_paths.xml
constexpr int kLanguageLetters = 2;
constexpr qint64 kChunk = 1 << 16;
constexpr auto kImportName = "import-%1.json";
constexpr auto kKeyService = "Klappe Companion";
// Where QtKeychain keeps the encrypted secrets on Android (their key stays in the Android
// Keystore); left out of the system's backup (android/res/xml), since no other phone can read it.
constexpr auto kKeystoreFile = "/keystore.ini";

#ifdef Q_OS_ANDROID
constexpr auto kCaStore = "AndroidCAStore";
constexpr auto kSystemAlias = "system:";       // the store's own entries; "user:" ones a person added
constexpr int kPemLine = 64;
constexpr auto kAuthority = ".fileprovider";    // the provider's authorities in the manifest
constexpr jint kGrantRead = 0x00000001;         // Intent.FLAG_GRANT_READ_URI_PERMISSION
constexpr jint kNewTask = 0x10000000;           // Intent.FLAG_ACTIVITY_NEW_TASK

QJniObject jstr(const QString &text)
{
    return QJniObject::fromString(text);
}

// A content:// URI of `path` through the FileProvider; invalid for a path it does not serve.
QJniObject providerUri(const QJniObject &context, const QString &path)
{
    QJniEnvironment env;
    const QString package = context.callObjectMethod("getPackageName", "()Ljava/lang/String;").toString();
    const QJniObject file("java/io/File", "(Ljava/lang/String;)V", jstr(path).object<jstring>());
    const QJniObject uri = QJniObject::callStaticObjectMethod(
        "androidx/core/content/FileProvider", "getUriForFile",
        "(Landroid/content/Context;Ljava/lang/String;Ljava/io/File;)Landroid/net/Uri;",
        context.object(), jstr(package + QLatin1String(kAuthority)).object<jstring>(), file.object());
    if (env.checkAndClearExceptions()) {
        return QJniObject();
    }
    return uri;
}

// Through JNI: QJniObject::callMethod clears the exception itself, this check would never see it.
bool startActivity(const QJniObject &context, const QJniObject &intent)
{
    QJniEnvironment env;
    const jmethodID start = env.findMethod(env->GetObjectClass(context.object()), "startActivity",
                                           "(Landroid/content/Intent;)V");
    env->CallVoidMethod(context.object(), start, intent.object());
    return !env.checkAndClearExceptions();
}

// file ──FileProvider──► content:// ──ACTION_SEND──► chooser ──► the app the user picks.
bool shareOnAndroid(const QString &path, const QString &mimeType)
{
    const QJniObject context = QNativeInterface::QAndroidApplication::context();
    if (!context.isValid()) {
        return false;
    }

    const QJniObject uri = providerUri(context, path);
    if (!uri.isValid()) {
        return false;       // a path the provider does not serve
    }

    QJniObject intent("android/content/Intent", "(Ljava/lang/String;)V",
                      jstr(QStringLiteral("android.intent.action.SEND")).object<jstring>());
    intent.callObjectMethod("setType", "(Ljava/lang/String;)Landroid/content/Intent;",
                            jstr(mimeType).object<jstring>());
    intent.callObjectMethod("putExtra", "(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;",
                            jstr(QStringLiteral("android.intent.extra.STREAM")).object<jstring>(), uri.object());
    intent.callObjectMethod("addFlags", "(I)Landroid/content/Intent;", kGrantRead);

    // Without a title: the system says "Share" in the device's language.
    QJniObject chooser = QJniObject::callStaticObjectMethod(
        "android/content/Intent", "createChooser",
        "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
        intent.object(), static_cast<jobject>(nullptr));
    chooser.callObjectMethod("addFlags", "(I)Landroid/content/Intent;", kNewTask);

    return startActivity(context, chooser);
}

// file ──FileProvider──► content:// ──ACTION_VIEW──► the app that shows the type (gallery, player).
bool openOnAndroid(const QString &path, const QString &mimeType)
{
    const QJniObject context = QNativeInterface::QAndroidApplication::context();
    if (!context.isValid()) {
        return false;
    }

    const QJniObject uri = providerUri(context, path);
    if (!uri.isValid()) {
        return false;
    }

    QJniObject intent("android/content/Intent", "(Ljava/lang/String;)V",
                      jstr(QStringLiteral("android.intent.action.VIEW")).object<jstring>());
    intent.callObjectMethod("setDataAndType", "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;",
                            uri.object(), jstr(mimeType).object<jstring>());
    intent.callObjectMethod("addFlags", "(I)Landroid/content/Intent;", kGrantRead | kNewTask);

    return startActivity(context, intent);
}

// DER bytes as one PEM block: base64 in lines of 64 between the two markers.
QString pemBlock(const QByteArray &der)
{
    const QByteArray base64 = der.toBase64();
    QString pem = QStringLiteral("-----BEGIN CERTIFICATE-----\n");
    for (qsizetype at = 0; at < base64.size(); at += kPemLine) {
        pem += QString::fromLatin1(base64.mid(at, kPemLine)) + QLatin1Char('\n');
    }
    return pem + QStringLiteral("-----END CERTIFICATE-----\n");
}

// KeyStore("AndroidCAStore") ──aliases──► "system:…" only ──getEncoded()──► PEM.
QString certificatesOnAndroid()
{
    QJniEnvironment env;
    const QJniObject store = QJniObject::callStaticObjectMethod(
        "java/security/KeyStore", "getInstance", "(Ljava/lang/String;)Ljava/security/KeyStore;",
        jstr(QLatin1String(kCaStore)).object<jstring>());
    if (env.checkAndClearExceptions() || !store.isValid()) {
        return QString();
    }
    store.callMethod<void>("load", "(Ljava/security/KeyStore$LoadStoreParameter;)V",
                           static_cast<jobject>(nullptr));
    const QJniObject aliases = store.callObjectMethod("aliases", "()Ljava/util/Enumeration;");
    if (env.checkAndClearExceptions() || !aliases.isValid()) {
        return QString();
    }

    QString pem;
    while (aliases.callMethod<jboolean>("hasMoreElements", "()Z")) {
        const QString alias = aliases.callObjectMethod("nextElement", "()Ljava/lang/Object;").toString();
        if (!alias.startsWith(QLatin1String(kSystemAlias))) {
            continue;
        }
        const QJniObject cert = store.callObjectMethod(
            "getCertificate", "(Ljava/lang/String;)Ljava/security/cert/Certificate;",
            jstr(alias).object<jstring>());
        const QJniObject encoded = cert.callObjectMethod("getEncoded", "()[B");
        if (env.checkAndClearExceptions() || !encoded.isValid()) {
            continue;
        }

        const auto bytes = encoded.object<jbyteArray>();
        QByteArray der(env->GetArrayLength(bytes), Qt::Uninitialized);
        env->GetByteArrayRegion(bytes, 0, der.size(), reinterpret_cast<jbyte *>(der.data()));
        pem += pemBlock(der);
    }
    return pem;
}
#endif

Platform::SecretStatus statusOf(const QKeychain::Job *job)
{
    if (job->error() == QKeychain::NoError) {
        return Platform::SecretStatus::Ok;
    }
    if (job->error() == QKeychain::EntryNotFound) {
        return Platform::SecretStatus::Missing;
    }
    return Platform::SecretStatus::Failed;
}

// A job for `key`. No parent: the backend's callback holds the job until it answers, then it
// deletes itself. No insecure fallback: a secret is never written in plain text.
template<typename Job>
Job *keyJob(const QString &key, const QString &settingsFile)
{
    auto *job = new Job(QLatin1String(kKeyService));
    job->setKey(key);
    job->setSettings(new QSettings(settingsFile, QSettings::IniFormat, job));
    return job;
}

// All of `in` into `out`. A read that gives nothing before the end, or a short write, is a
// failure: the copy would be cut short.
bool pump(QFile &in, QFileDevice &out)
{
    while (!in.atEnd()) {
        const QByteArray chunk = in.read(kChunk);
        if (chunk.isEmpty() || out.write(chunk) != chunk.size()) {
            return false;
        }
    }
    return in.error() == QFileDevice::NoError;
}

// Copies src to dst; both may be content:// URLs on Android (QFile opens them there). Only
// true when every byte was written and the target closed without error. A plain path is
// written through QSaveFile (a temporary file renamed on success), so a failed copy leaves
// no cut-off file behind; a content:// URL is written in place.
bool copyFile(const QString &src, const QString &dst)
{
    QFile in(src);
    if (!in.open(QIODevice::ReadOnly)) {
        return false;
    }

    if (!dst.startsWith(QLatin1String("content:"))) {
        QSaveFile out(dst);
        if (!out.open(QIODevice::WriteOnly) || !pump(in, out)) {
            out.cancelWriting();
            return false;
        }
        return out.commit();
    }

    QFile out(dst);
    if (!out.open(QIODevice::WriteOnly | QIODevice::Truncate)) {
        return false;
    }
    const bool copied = pump(in, out) && out.flush();
    out.close();
    return copied && out.error() == QFileDevice::NoError;
}

// A QUrl as QFile wants it: content:// stays whole, file:// becomes a path.
QString fileName(const QUrl &url)
{
    return url.isLocalFile() ? url.toLocalFile() : url.toString();
}

} // namespace

Platform::Platform(QObject *parent)
    : QObject(parent)
{
    // Qt's reachability backend (NetworkManager, Windows, Android …). Anything but
    // "disconnected" counts as online: a server in the local network is reachable too.
    if (!QNetworkInformation::loadDefaultBackend()) {
        return;
    }
    QNetworkInformation *info = QNetworkInformation::instance();
    const auto update = [this, info]() {
        const bool online = info->reachability() != QNetworkInformation::Reachability::Disconnected;
        if (online == m_online) {
            return;
        }
        m_online = online;
        Q_EMIT onlineChanged();
    };
    update();
    connect(info, &QNetworkInformation::reachabilityChanged, this, update);
}

bool Platform::online() const
{
    return m_online;
}

QString Platform::dataDir() const
{
    return QStandardPaths::writableLocation(QStandardPaths::AppDataLocation) + QLatin1String(kDataSub);
}

QString outboxFolder()
{
#ifdef Q_OS_ANDROID
    // The provider's <cache-path> is context.getCacheDir(), so from there and not from Qt's mapping.
    const QJniObject context = QNativeInterface::QAndroidApplication::context();
    const QJniObject cache = context.callObjectMethod("getCacheDir", "()Ljava/io/File;");
    return cache.callObjectMethod("getAbsolutePath", "()Ljava/lang/String;").toString()
        + QLatin1String(kOutboxSub);
#else
    return QStandardPaths::writableLocation(QStandardPaths::CacheLocation) + QLatin1String(kOutboxSub);
#endif
}

QString Platform::outboxDir() const
{
    return outboxFolder();
}

QString Platform::language() const
{
    return QLocale::system().name().left(kLanguageLetters);
}

bool Platform::canShare() const
{
#ifdef Q_OS_ANDROID
    return true;
#else
    return false;
#endif
}

bool Platform::share(const QString &path, const QString &mimeType)
{
#ifdef Q_OS_ANDROID
    return shareOnAndroid(path, mimeType);
#else
    Q_UNUSED(path)
    Q_UNUSED(mimeType)
    return false;
#endif
}

void Platform::setTurning(Platform::Turning turning)
{
#ifdef Q_OS_ANDROID
    // android.content.pm.ActivityInfo
    constexpr jint kScreenOrientationPortrait = 1;
    constexpr jint kScreenOrientationFullSensor = 10;
    const jint orientation = turning == Turning::Free ? kScreenOrientationFullSensor : kScreenOrientationPortrait;
    // Only on Android's main thread; it turns the window, Qt follows.
    QNativeInterface::QAndroidApplication::runOnAndroidMainThread([orientation] {
        QJniObject activity = QNativeInterface::QAndroidApplication::context();
        activity.callMethod<void>("setRequestedOrientation", "(I)V", orientation);
    });
#else
    Q_UNUSED(turning)
#endif
}

void Platform::feel(Platform::Touch touch)
{
#ifdef Q_OS_ANDROID
    QNativeInterface::QAndroidApplication::runOnAndroidMainThread([touch] {
        if (!strike(touch)) {
            tickView(touch);
        }
    });
#else
    Q_UNUSED(touch)
#endif
}

QString Platform::keepStill(const QImage &picture, const QRectF &crop, const QString &top, const QString &bottom,
                           const QVariantMap &look)
{
    if (picture.isNull()) {
        return {};
    }
    const StillBands::Look colors{look.value(QStringLiteral("family")).toString(),
                                  look.value(QStringLiteral("ink")).value<QColor>(),
                                  look.value(QStringLiteral("ground")).value<QColor>()};
    const QRectF whole(QPointF(0, 0), QSizeF(picture.size()));
    const QRect cut = QRectF(crop.x() * whole.width(), crop.y() * whole.height(), crop.width() * whole.width(),
                             crop.height() * whole.height())
                          .toAlignedRect()
                          .intersected(picture.rect());
    const QImage still = StillBands::draw(cut.isEmpty() ? picture : picture.copy(cut), top, bottom, colors);

    QDir().mkpath(outboxFolder());
    const QString name = QStringLiteral("still-%1.jpg").arg(QDateTime::currentMSecsSinceEpoch());

    return still.save(outboxFolder() + QLatin1Char('/') + name, "JPG", kJpegQuality) ? name : QString();
}

QString Platform::deviceModel() const
{
#ifdef Q_OS_ANDROID
    const auto field = [](const char *name) {
        return QJniObject::getStaticObjectField<jstring>("android/os/Build", name).toString();
    };
    return field("MANUFACTURER") + QLatin1Char(' ') + field("MODEL");
#else
    return QSysInfo::prettyProductName();
#endif
}

bool Platform::open(const QString &path, const QString &mimeType)
{
#ifdef Q_OS_ANDROID
    return openOnAndroid(path, mimeType);
#else
    return QDesktopServices::openUrl(QUrl::fromLocalFile(path));
#endif
}

bool Platform::copyOut(const QString &path, const QUrl &targetUrl)
{
    return copyFile(path, fileName(targetUrl));
}

QString Platform::certificates() const
{
#ifdef Q_OS_ANDROID
    return certificatesOnAndroid();
#else
    QString pem;
    for (const QSslCertificate &cert : QSslConfiguration::systemCaCertificates()) {
        pem += QString::fromLatin1(cert.toPem());
    }
    return pem;
#endif
}

void Platform::readSecret(const QString &key)
{
    auto *job = keyJob<QKeychain::ReadPasswordJob>(key, keystoreFile());
    connect(job, &QKeychain::Job::finished, this, [this, job, key] {
        Q_EMIT secretRead(key, statusOf(job), job->textData());
    });
    job->start();
}

void Platform::writeSecret(const QString &key, const QString &secret)
{
    auto *job = keyJob<QKeychain::WritePasswordJob>(key, keystoreFile());
    job->setTextData(secret);
    connect(job, &QKeychain::Job::finished, this, [this, job, key] {
        Q_EMIT secretWritten(key, statusOf(job));
    });
    job->start();
}

void Platform::deleteSecret(const QString &key)
{
    auto *job = keyJob<QKeychain::DeletePasswordJob>(key, keystoreFile());
    connect(job, &QKeychain::Job::finished, this, [this, job, key] {
        const bool gone = job->error() == QKeychain::EntryNotFound;
        Q_EMIT secretDeleted(key, gone ? Platform::SecretStatus::Ok : statusOf(job));
    });
    job->start();
}

QString Platform::keystoreFile() const
{
    return QStandardPaths::writableLocation(QStandardPaths::AppDataLocation) + QLatin1String(kKeystoreFile);
}

QString Platform::copyIn(const QUrl &sourceUrl)
{
    QDir().mkpath(outboxDir());

    const QString name = QString::fromLatin1(kImportName).arg(++m_importCount);
    if (!copyFile(fileName(sourceUrl), outboxDir() + QLatin1Char('/') + name)) {
        return QString();
    }
    return name;
}
