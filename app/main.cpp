// Starts the QML shell; all logic lives in the Rust bridge (Companion.Bridge).
#include <QDateTime>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickStyle>

#include "platform/trace_provider.h"
#ifdef COMPANION_DEMO
#include "demo/demo.h"
#endif

int main(int argc, char *argv[])
{
    // Qt Multimedia's FFmpeg backend shows a black preview on the phone; its Android backend
    // works, and is the only one in the APK. Before the application: Qt reads it at start.
#ifdef Q_OS_ANDROID
    qputenv("QT_MEDIA_BACKEND", "android");
#endif

    // The start for the timing of the start page (Timing.qml), before anything is made.
    const qint64 startEpochMs = QDateTime::currentMSecsSinceEpoch();

    QGuiApplication app(argc, argv);
    QGuiApplication::setOrganizationName(QStringLiteral("shrippen"));
    QGuiApplication::setApplicationName(QStringLiteral("klappe-companion"));

    // Android has no Breeze controls; Material fits the dark set (NF-03).
#ifdef Q_OS_ANDROID
    QQuickStyle::setStyle(QStringLiteral("Material"));
#endif

    QQmlApplicationEngine engine;
    engine.addImageProvider(QStringLiteral("traces"), new TraceProvider);
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app,
                     []() { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.setInitialProperties({{QStringLiteral("startEpochMs"), startEpochMs}});
    engine.loadFromModule("Companion", "Main");
#ifdef COMPANION_DEMO
    // scripts/check-no-demo.sh looks for this mark in the binary: a release that carries it fails.
    // Split here, so shipped sources do not carry it.
    qInfo("COMPANION-DEMO" "-BUILD");
    if (!engine.rootObjects().isEmpty()) {
        Demo::shoot(engine.rootObjects().first());
    }
#endif
    return app.exec();
}
