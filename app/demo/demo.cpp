#include "demo.h"

#include <QCoreApplication>
#include <QDir>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QQmlContext>
#include <QQmlExpression>
#include <QQuickWindow>
#include <QTimer>

namespace {

// The window of a shot without its own `viewport`: a phone.
constexpr int kPhoneWidth = 412;
constexpr int kPhoneHeight = 915;
// After each step of a shot: the page slides in, lists fill. The window needs the same before its
// first shot, while the pages are made.
constexpr int kSettleMs = 2500;
// Back to the start page, whatever a shot left open (Main.qml).
const QString kReset = QStringLiteral("pageStack.get(0).footer.visible = true; root.toStart()");
// Before the picture: the start page's buttons show through a page above it on the desktop, as a
// ghost over the page's bottom bar. Only on a page above it: the start page is the shot itself.
const QString kHideBelow = QStringLiteral("if (pageStack.currentIndex > 0) { pageStack.get(0).footer.visible = false }");
constexpr int kHideMs = 300;

// One step of a shot: JavaScript in the window's scope (Main.qml: root, the singletons).
void run(QObject *window, const QString &script)
{
    QQmlExpression expression(qmlContext(window), window, script);
    expression.evaluate();
    if (expression.hasError()) {
        qWarning("Demo: step failed: %s", qPrintable(expression.error().toString()));
    }
}

} // namespace

void Demo::shoot(QObject *object)
{
    auto *window = qobject_cast<QQuickWindow *>(object);
    const QJsonArray plan = QJsonDocument::fromJson(qgetenv("SHOT_PLAN")).array();
    const QDir dir(qEnvironmentVariable("SHOT_DIR"));
    if (!window || plan.isEmpty() || dir.path() == QLatin1String(".")) {
        return;
    }

    // Phone size before the pages are made: a page made at another size keeps its first layout.
    window->resize(kPhoneWidth, kPhoneHeight);

    // Each shot: back to the start page, its size, its steps one after another, the picture.
    int delay = kSettleMs;
    for (const QJsonValue &v : plan) {
        const QJsonObject shot = v.toObject();
        // Taken by hand (demo/shots.json says why): nothing to do here.
        if (shot.contains(QStringLiteral("manual"))) {
            continue;
        }
        const QJsonArray size = shot.value(QStringLiteral("viewport")).toArray();
        QTimer::singleShot(delay, window, [window, size] {
            window->resize(size.size() == 2 ? QSize(size[0].toInt(), size[1].toInt()) : QSize(kPhoneWidth, kPhoneHeight));
            run(window, kReset);
        });
        delay += kSettleMs;

        for (const QJsonValue &step : shot.value(QStringLiteral("steps")).toArray()) {
            QTimer::singleShot(delay, window, [window, script = step.toString()] { run(window, script); });
            delay += kSettleMs;
        }

        QTimer::singleShot(delay, window, [window] { run(window, kHideBelow); });
        delay += kHideMs;

        QTimer::singleShot(delay, window, [window, dir, name = shot.value(QStringLiteral("name")).toString()] {
            if (!window->grabWindow().save(dir.filePath(name + QStringLiteral(".png")))) {
                qWarning("Demo: shot %s not saved", qPrintable(name));
            }
        });
        delay += kSettleMs / 3;
    }
    QTimer::singleShot(delay, window, &QCoreApplication::quit);
}
