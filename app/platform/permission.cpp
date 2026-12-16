#include "permission.h"

#ifdef Q_OS_ANDROID
#include <QJniArray>
#include <QJniObject>

namespace {

// Ours alone: Qt lets the answer to a number it does not know pass.
constexpr jint kRequest = 0x4b43;
constexpr int kLookMs = 50;
// The question takes the focus, also one Android refuses by itself. If that does not happen within
// this time, there was none.
constexpr int kQuestionMs = 3000;

bool hasFocus()
{
    const QJniObject activity = QNativeInterface::QAndroidApplication::context();

    return activity.callMethod<jboolean>("hasWindowFocus");
}

} // namespace

void askAndroid(QObject *context, const QStringList &names, std::function<void()> closed)
{
    // Looks itself: Qt's own signals of the app going to the back come late or not at all here.
    auto *look = new QTimer(context);
    QObject::connect(look, &QTimer::timeout, look, [look, closed, asking = false, looks = 0]() mutable {
        const bool here = hasFocus();
        asking = asking || !here;
        if (asking ? !here : ++looks * kLookMs < kQuestionMs) {
            return;
        }

        look->stop();
        look->deleteLater();
        closed();
    });
    look->start(kLookMs);

    QNativeInterface::QAndroidApplication::runOnAndroidMainThread([names] {
        const QJniObject activity = QNativeInterface::QAndroidApplication::context();
        activity.callMethod<void>("requestPermissions", QJniArray<QString>(names), kRequest);
    });
}
#endif
