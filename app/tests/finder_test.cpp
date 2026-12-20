// The Sucher's camera after a start that failed (platform/finder.h), with made-up cameras in place
// of the phone's. Runs with the build: a failure fails it.
#include "finder.h"

#include <QGuiApplication>
#include <cstdio>

namespace {

int opened = 0;
FinderDevice::OnLost lost;

class MadeUp final : public FinderDevice
{
public:
    std::vector<LensChoice::Camera> cameras() override { return {{"0", 5.6, 4.4, 1, 8}}; }
    const char *open(const std::string &, OnFrame, OnLost told) override
    {
        ++opened;
        lost = std::move(told);
        return nullptr;
    }
    void zoom(double) override { }
    void expose(double, Meter) override { }
    bool settled() const override { return false; }
    double exposureReach() const override { return 0; }
    void close() override { }
};

void settle()
{
    for (int i = 0; i < 20; ++i) {
        QCoreApplication::processEvents(QEventLoop::AllEvents, 5);
    }
}

} // namespace

std::unique_ptr<FinderDevice> FinderDevice::make()
{
    return std::make_unique<MadeUp>();
}

int main(int argc, char **argv)
{
    qputenv("QT_QPA_PLATFORM", "offscreen");
    QGuiApplication app(argc, argv);
    Finder finder;
    finder.open();
    settle();
    lost();
    settle();
    if (opened != 1 || finder.error().isEmpty()) {
        std::fprintf(stderr, "FAIL finder: a camera without a picture is told\n");
        return 1;
    }

    // The page closes the camera a moment after it is left; back sooner, it only opens again.
    finder.open();
    settle();
    if (opened != 2 || !finder.error().isEmpty()) {
        std::fprintf(stderr, "FAIL finder: opened again it is not tried anew\n");
        return 1;
    }
    return 0;
}
