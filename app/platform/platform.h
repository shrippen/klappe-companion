#pragma once

#include <QObject>
#include <QString>
#include <QUrl>
#include <QtQml/qqmlregistration.h>

// What only the OS can do: the app's folders, share dialog, save to / import from a folder
// picked by the user. Works on files and paths; knows no module.
class Platform : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(QString dataDir READ dataDir CONSTANT)
    Q_PROPERTY(QString outboxDir READ outboxDir CONSTANT)
    Q_PROPERTY(bool canShare READ canShare CONSTANT)
    Q_PROPERTY(QString language READ language CONSTANT)

public:
    explicit Platform(QObject *parent = nullptr);

    QString dataDir() const;
    QString outboxDir() const;
    bool canShare() const;

    // The device language, two letters: "de", "en".
    QString language() const;

    // Share dialog with one file from outboxDir(). False if none could be started.
    Q_INVOKABLE bool share(const QString &path, const QString &mimeType);

    // Copies a file to a URL chosen in a save dialog (content:// on Android).
    Q_INVOKABLE bool copyOut(const QString &path, const QUrl &targetUrl);

    // Copies a picked file into outboxDir() as import-<n>.json; returns its name, "" on failure.
    Q_INVOKABLE QString copyIn(const QUrl &sourceUrl);

private:
    int m_importCount = 0;
};
