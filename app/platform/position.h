#pragma once

#include <QObject>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

#include <optional>

// Where the phone is, in degrees.
struct Fix
{
    double lat = 0;
    double lon = 0;
};

// The newest position the system knows, `maxAgeMs` old at most; of several of the same moment the
// most exact. None without the permission, and none on the desktop. QtPositioning is not in the
// Android kit, so it goes through JNI.
std::optional<Fix> lastFix(qint64 maxAgeMs);

// The phone's position for a page that wants it with a picture. The system keeps the last known one
// fresh only while somebody asks for updates, so a page follows while it shows.
class Position : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    // This system can tell the position at all.
    Q_PROPERTY(bool available READ available CONSTANT)
    Q_PROPERTY(bool following READ following WRITE setFollowing NOTIFY followingChanged)

public:
    explicit Position(QObject *parent = nullptr);
    ~Position() override;

    bool available() const;
    bool following() const;
    void setFollowing(bool following);

    // Asks the person for the permission, where it is not given or refused yet; `answered` follows.
    Q_INVOKABLE void ask();

    // `{lat, lon}`, empty when none is known that is fresh.
    Q_INVOKABLE QVariantMap last() const;

Q_SIGNALS:
    void followingChanged();
    void answered(bool granted);

private:
    bool m_following = false;
};
