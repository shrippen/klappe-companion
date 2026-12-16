#include "permission.h"

#ifdef Q_OS_ANDROID
#include "question_turn.h"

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

} // namespace

void askAndroid(QObject *context, const QStringList &names, std::function<void()> closed)
{
    // Looks itself: Qt's own signals of the app going to the back come late or not at all here.
    auto *look = new QTimer(context);
    QObject::connect(look, &QTimer::timeout, look, [look, closed, turn = QuestionTurn()]() mutable {
        if (turn.look(focus()) == QuestionTurn::Step::Wait) {
            return;
        }

        look->stop();
        look->deleteLater();
        closed();
    });
    look->start(QuestionTurn::kLookMs);

    QNativeInterface::QAndroidApplication::runOnAndroidMainThread([names] {
        const QJniObject activity = QNativeInterface::QAndroidApplication::context();
        activity.callMethod<void>("requestPermissions", QJniArray<QString>(names), kRequest);
    });
}
#endif
