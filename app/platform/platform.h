#pragma once

#include <QObject>
#include <QVariantMap>
#include <QRectF>
#include <QImage>
#include <QString>
#include <QUrl>
#include <QtQml/qqmlregistration.h>

// What only the OS can do: the app's folders, share dialog, save to / import from a folder
// picked by the user, the trusted certificates and the keystore. Works on files and paths;
// knows no module.
class Platform : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(QString dataDir READ dataDir CONSTANT)
    Q_PROPERTY(QString outboxDir READ outboxDir CONSTANT)
    Q_PROPERTY(bool canShare READ canShare CONSTANT)
    Q_PROPERTY(QString language READ language CONSTANT)
    Q_PROPERTY(bool online READ online NOTIFY onlineChanged)

public:
    // How a keystore call ended: `Missing` when nothing is kept under the key.
    enum class SecretStatus { Ok, Missing, Failed };
    Q_ENUM(SecretStatus)

    // How the window follows the device: upright only (the app), or every way the device is held
    // (the light meter, whose views differ held upright and on its side).
    enum class Turning { Upright, Free };
    Q_ENUM(Turning)

    // What a hand feels of a control: a wheel runs between two options, clicks into one, is turned
    // against its end; a picture is taken.
    enum class Touch { Grain, Detent, Stop, Shutter };
    Q_ENUM(Touch)

    explicit Platform(QObject *parent = nullptr);

    QString dataDir() const;
    QString outboxDir() const;
    bool canShare() const;

    // The device language, two letters: "de", "en".
    QString language() const;

    // The device has a network connection. True while Qt knows no better (no backend loaded),
    // so nothing waits for a signal that never comes.
    bool online() const;

    // Share dialog with one file from outboxDir(). False if none could be started.
    Q_INVOKABLE bool share(const QString &path, const QString &mimeType);

    // Opens a kept file (a photo, a voice note) in the app that shows it. On Android through the
    // FileProvider (res/xml/share_paths.xml); on the desktop in the default program. False if none.
    Q_INVOKABLE bool open(const QString &path, const QString &mimeType);

    // The phone's maker and model as the system names them ("Google Pixel 4"); on the desktop
    // the system's name. For a colour chart sent in (no other detail of the device).
    Q_INVOKABLE QString deviceModel() const;

    // Lets the window turn with the device or holds it upright. On the desktop nothing.
    Q_INVOKABLE void setTurning(Platform::Turning turning);

    // Lets the device tick as `touch` feels, as far as the person allows it in the system's
    // settings. Where there is no motor (the desktop) nothing.
    Q_INVOKABLE void feel(Platform::Touch touch);

    // Writes `picture` (as the page shows it), cut to `crop` (its share of the picture, 0 to 1;
    // the frame lines' inside) with a band for `top` and `bottom` into the outbox as a JPEG; its
    // name, empty when that failed. `look`: {family, ink, ground}.
    Q_INVOKABLE QString keepStill(const QImage &picture, const QRectF &crop, const QString &top,
                                  const QString &bottom, const QVariantMap &look);

    // Copies a file to a URL chosen in a save dialog (content:// on Android).
    Q_INVOKABLE bool copyOut(const QString &path, const QUrl &targetUrl);

    // Copies a picked file into outboxDir() as import-<n>.json; returns its name, "" on failure.
    Q_INVOKABLE QString copyIn(const QUrl &sourceUrl);

    // The certificates this device trusts for HTTPS, as PEM: the system's store. On Android only
    // its own "system:" entries of AndroidCAStore, never one a person or a device manager added;
    // on the desktop the system's store as the administrator keeps it.
    Q_INVOKABLE QString certificates() const;

    // The system's keystore (QtKeychain: Android Keystore, Secret Service or KWallet, Windows,
    // macOS). It may wait for the person to unlock it, so the answer comes as a signal.
    Q_INVOKABLE void readSecret(const QString &key);
    Q_INVOKABLE void writeSecret(const QString &key, const QString &secret);
    // An entry that is not there counts as deleted (status Ok).
    Q_INVOKABLE void deleteSecret(const QString &key);

Q_SIGNALS:
    void onlineChanged();
    void secretRead(const QString &key, Platform::SecretStatus status, const QString &secret);
    void secretWritten(const QString &key, Platform::SecretStatus status);
    void secretDeleted(const QString &key, Platform::SecretStatus status);

private:
    QString keystoreFile() const;

    int m_importCount = 0;
    bool m_online = true;
};
