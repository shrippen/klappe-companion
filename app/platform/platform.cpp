#include "platform.h"

#include <QDir>
#include <QFile>
#include <QLocale>
#include <QSaveFile>
#include <QStandardPaths>

#ifdef Q_OS_ANDROID
#include <QCoreApplication>
#include <QJniEnvironment>
#include <QJniObject>
#endif

namespace {

constexpr auto kDataSub = "/data";
constexpr auto kOutboxSub = "/outbox";     // <cache-path> in android/res/xml/share_paths.xml
constexpr int kLanguageLetters = 2;
constexpr qint64 kChunk = 1 << 16;
constexpr auto kImportName = "import-%1.json";

#ifdef Q_OS_ANDROID
constexpr auto kAuthority = ".fileprovider";    // the provider's authorities in the manifest
constexpr jint kGrantRead = 0x00000001;         // Intent.FLAG_GRANT_READ_URI_PERMISSION
constexpr jint kNewTask = 0x10000000;           // Intent.FLAG_ACTIVITY_NEW_TASK

QJniObject jstr(const QString &text)
{
    return QJniObject::fromString(text);
}

// file ──FileProvider──► content:// ──ACTION_SEND──► chooser ──► the app the user picks.
bool shareOnAndroid(const QString &path, const QString &mimeType)
{
    const QJniObject context = QNativeInterface::QAndroidApplication::context();
    if (!context.isValid()) {
        return false;
    }

    QJniEnvironment env;
    const QString package = context.callObjectMethod("getPackageName", "()Ljava/lang/String;").toString();
    const QJniObject file("java/io/File", "(Ljava/lang/String;)V", jstr(path).object<jstring>());
    const QJniObject uri = QJniObject::callStaticObjectMethod(
        "androidx/core/content/FileProvider", "getUriForFile",
        "(Landroid/content/Context;Ljava/lang/String;Ljava/io/File;)Landroid/net/Uri;",
        context.object(), jstr(package + QLatin1String(kAuthority)).object<jstring>(), file.object());
    if (env.checkAndClearExceptions() || !uri.isValid()) {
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

    // Through JNI: QJniObject::callMethod clears the exception itself, this check would never see it.
    const jmethodID start = env.findMethod(env->GetObjectClass(context.object()), "startActivity",
                                           "(Landroid/content/Intent;)V");
    env->CallVoidMethod(context.object(), start, chooser.object());
    return !env.checkAndClearExceptions();
}
#endif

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
}

QString Platform::dataDir() const
{
    return QStandardPaths::writableLocation(QStandardPaths::AppDataLocation) + QLatin1String(kDataSub);
}

QString Platform::outboxDir() const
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

bool Platform::copyOut(const QString &path, const QUrl &targetUrl)
{
    return copyFile(path, fileName(targetUrl));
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
