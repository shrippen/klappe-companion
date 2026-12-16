#include "permission.h"

#ifdef Q_OS_ANDROID
#include "question_turn.h"

#include <QElapsedTimer>
#include <QJniArray>
#include <QJniObject>

namespace {

// Ours alone: Qt lets the answer to a number it does not know pass.
constexpr jint kRequest = 0x4b43;

QuestionTurn::Focus focus()
{
    const QJniObject activity = QNativeInterface::QAndroidApplication::context();

    return activity.callMethod<jboolean>("hasWindowFocus") ? QuestionTurn::Focus::Here : QuestionTurn::Focus::Gone;
}

QElapsedTimer started()
{
    QElapsedTimer timer;
    timer.start();

    return timer;
}

} // namespace

void askAndroid(QObject *context, const QStringList &names, std::function<bool()> granted,
                std::function<void(bool)> done)
{
    // Looks itself: Qt's own signals of the app going to the back come late or not at all here.
    auto *look = new QTimer(context);
    QObject::connect(look, &QTimer::timeout, look, [look, granted, done, turn = QuestionTurn(),
                                                 since = started()]() mutable {
        const bool allowed = granted();
        const auto right = allowed ? QuestionTurn::Right::Granted : QuestionTurn::Right::Missing;
        if (turn.look(focus(), right, since.restart()) == QuestionTurn::Step::Wait) {
            return;
        }

        look->stop();
        look->deleteLater();
        done(allowed);
    });
    look->start(QuestionTurn::kLookMs);

    QNativeInterface::QAndroidApplication::runOnAndroidMainThread([names] {
        const QJniObject activity = QNativeInterface::QAndroidApplication::context();
        activity.callMethod<void>("requestPermissions", QJniArray<QString>(names), kRequest);
    });
}
#endif
