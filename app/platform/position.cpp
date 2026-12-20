#include "position.h"

#include "permission.h"

#include <QCoreApplication>
#include <QDateTime>

#ifdef Q_OS_ANDROID
#include <QJniEnvironment>
#include <QJniObject>

#include <algorithm>
#include <vector>
#endif

namespace {

// Driving on to the next location takes longer than this.
constexpr qint64 kFreshMs = 2 * 60 * 1000;
// Positions this far apart count as one moment.
constexpr qint64 kSameMomentMs = 20 * 1000;

#ifdef Q_OS_ANDROID
constexpr auto kProviders = {"gps", "fused", "network", "passive"};
constexpr jlong kEveryMs = 5000;
constexpr jfloat kEveryMetres = 0;
constexpr float kUnknownMetres = 100000;
constexpr float kTooOldMetres = 2 * kUnknownMetres;
constexpr jint kFlagUpdateCurrent = 0x08000000;     // PendingIntent.FLAG_UPDATE_CURRENT
constexpr jint kFlagMutable = 0x02000000;           // PendingIntent.FLAG_MUTABLE, since Android 12
constexpr int kAndroidWithMutable = 31;
constexpr auto kUpdateAction = "io.github.shrippen.KlappeCompanion.POSITION";

QJniObject text(const char *value)
{
    return QJniObject::fromString(QLatin1String(value));
}

QJniObject locationManager()
{
    const QJniObject context = QNativeInterface::QAndroidApplication::context();

    return context.callObjectMethod("getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;",
                                    text("location").object<jstring>());
}

// A position a provider knows: when it was, and how far it may be off.
struct Known
{
    QJniObject where;
    qint64 time = 0;
    float metres = 0;
};

// The updates go to an intent of this app that nobody receives: only their side effect counts, that
// the last known position stays fresh. A listener would need Java code.
QJniObject updateIntent()
{
    const QJniObject context = QNativeInterface::QAndroidApplication::context();
    QJniObject intent("android/content/Intent", "(Ljava/lang/String;)V", text(kUpdateAction).object<jstring>());
    intent.callObjectMethod("setPackage", "(Ljava/lang/String;)Landroid/content/Intent;",
                            context.callObjectMethod<jstring>("getPackageName").object<jstring>());

    // The system fills the position in, so the intent must be mutable.
    const int sdk = QNativeInterface::QAndroidApplication::sdkVersion();
    const jint flags = kFlagUpdateCurrent | (sdk >= kAndroidWithMutable ? kFlagMutable : 0);

    return QJniObject::callStaticObjectMethod(
        "android/app/PendingIntent", "getBroadcast",
        "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;",
        context.object(), 0, intent.object(), flags);
}

void follow(bool on)
{
    const QJniObject manager = locationManager();
    const QJniObject intent = updateIntent();
    QJniEnvironment env;
    if (env.checkAndClearExceptions() || !manager.isValid() || !intent.isValid()) {
        return;
    }

    manager.callMethod<void>("removeUpdates", "(Landroid/app/PendingIntent;)V", intent.object());
    env.checkAndClearExceptions();
    if (!on) {
        return;
    }

    for (const char *name : {"gps", "network"}) {
        manager.callMethod<void>("requestLocationUpdates", "(Ljava/lang/String;JFLandroid/app/PendingIntent;)V",
                                 text(name).object<jstring>(), kEveryMs, kEveryMetres, intent.object());
        // No permission, or a phone without this provider: the others go on.
        env.checkAndClearExceptions();
    }
}
#endif

} // namespace

std::optional<Fix> lastFix(qint64 maxAgeMs)
{
#ifdef Q_OS_ANDROID
    const QJniObject manager = locationManager();
    if (!manager.isValid()) {
        return std::nullopt;
    }

    QJniEnvironment env;
    std::vector<Known> known;
    qint64 newest = 0;
    for (const char *name : kProviders) {
        const QJniObject loc = manager.callObjectMethod(
            "getLastKnownLocation", "(Ljava/lang/String;)Landroid/location/Location;", text(name).object<jstring>());
        if (env.checkAndClearExceptions() || !loc.isValid()) {
            continue;       // no permission, or no position from this provider
        }
        const bool told = loc.callMethod<jboolean>("hasAccuracy");
        known.push_back({loc, loc.callMethod<jlong>("getTime"), told ? loc.callMethod<jfloat>("getAccuracy") : kUnknownMetres});
        newest = std::max(newest, known.back().time);
    }

    if (known.empty() || QDateTime::currentMSecsSinceEpoch() - newest > maxAgeMs) {
        return std::nullopt;
    }

    // Of those of one moment the most exact: the network's, a moment newer and a street away, must
    // not win over GPS.
    const auto worth = [newest](const Known &k) { return newest - k.time > kSameMomentMs ? kTooOldMetres : k.metres; };
    const QJniObject best = std::min_element(known.begin(), known.end(),
                                             [worth](const Known &a, const Known &b) { return worth(a) < worth(b); })->where;

    return Fix{best.callMethod<jdouble>("getLatitude"), best.callMethod<jdouble>("getLongitude")};
#else
    Q_UNUSED(maxAgeMs)
    return std::nullopt;
#endif
}

Position::Position(QObject *parent)
    : QObject(parent)
{
}

Position::~Position()
{
    setFollowing(false);
}

bool Position::available() const
{
#ifdef Q_OS_ANDROID
    return true;
#else
    return false;
#endif
}

bool Position::following() const
{
    return m_following;
}

void Position::setFollowing(bool following)
{
    if (m_following == following) {
        return;
    }

    m_following = following;
#ifdef Q_OS_ANDROID
    follow(following);
#endif
    Q_EMIT followingChanged();
}

void Position::ask()
{
    // Whoever gave only the approximate one is not asked again for more.
    QLocationPermission where;
    const auto approximate = [where] { return qApp->checkPermission(where) == Qt::PermissionStatus::Granted; };
    if (!approximate()) {
        where.setAccuracy(QLocationPermission::Precise);
    }
    PhoneCamera::ask(this, where, [this, approximate](bool asAsked) {
        // Only the approximate one given is a refusal for Qt, but the position comes all the same.
        const bool granted = asAsked || approximate();
#ifdef Q_OS_ANDROID
        // Followed before the permission came: nothing was requested then.
        if (granted && m_following) {
            follow(true);
        }
#endif
        Q_EMIT answered(granted);
    });
}

QVariantMap Position::last() const
{
    const std::optional<Fix> fix = lastFix(kFreshMs);
    if (!fix) {
        return {};
    }

    return {{QStringLiteral("lat"), fix->lat}, {QStringLiteral("lon"), fix->lon}};
}
