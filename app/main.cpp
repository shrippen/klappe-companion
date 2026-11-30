// Starts the QML shell; all logic lives in the Rust bridge (Companion.Bridge).
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickStyle>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QGuiApplication::setOrganizationName(QStringLiteral("shrippen"));
    QGuiApplication::setApplicationName(QStringLiteral("klappe-companion"));

    // Android has no Breeze controls; Material fits the dark set (NF-03).
#ifdef Q_OS_ANDROID
    QQuickStyle::setStyle(QStringLiteral("Material"));
#endif

    QQmlApplicationEngine engine;
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app,
                     []() { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.loadFromModule("Companion", "Main");
    return app.exec();
}
