#pragma once

#include <QCoreApplication>
#include <QGuiApplication>
#include <QObject>
#include <QPermission>
#include <QTimer>
#include <functional>
#include <memory>

constexpr int kPermissionDelayMs = 500;
constexpr int kPermissionTries = 5;

// Asks for a permission and tells `done` whether it was granted. A refusal that came without a
// dialog (the app never lost the focus) was Qt's own: it refuses a request, as "denied", while an
// accessibility service (KDE Connect on the owner's phone) holds its lock on the screen change.
// That is asked again, a few times.
template<typename Permission>
void ask(QObject *context, const Permission &permission, std::function<void(bool)> done, int attempt = 0)
{
    // Granted already: Qt would refuse even this request while the lock is held. The answer comes
    // later all the same: the caller opens its page first, as starting a camera blocks.
    if (qApp->checkPermission(permission) == Qt::PermissionStatus::Granted) {
        QTimer::singleShot(0, context, [=] { done(true); });
        return;
    }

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
