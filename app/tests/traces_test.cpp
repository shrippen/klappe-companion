// The waveform and vectorscope of a picture (platform/traces.h). Built and run with the desktop app
// (CMakeLists.txt): a failure fails the build. Colours here are test values only.
#include "trace_worker.h"
#include "traces.h"

#include <QCoreApplication>
#include <QSemaphore>

#include <QElapsedTimer>
#include <QtMath>
#include <cstdio>

namespace {

using namespace Traces;

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL traces: %s\n", what);
        failures++;
    }
}

const TraceColors kColors{Qt::white, Qt::red, Qt::green, Qt::blue};
constexpr QSize kPicture{320, 240};
constexpr QSize kWave{256, 128};
constexpr int kScope = 256;
constexpr double kLimitMs = 50;

QImage filled(QColor color)
{
    QImage image(kPicture, QImage::Format_RGBX8888);
    image.fill(color);

    return image;
}

bool lit(const QImage &image, int x, int y)
{
    return qAlpha(image.pixel(x, y)) > 0;
}

int litInRow(const QImage &image, int y, int x0, int x1)
{
    int n = 0;
    for (int x = x0; x < x1; ++x) {
        n += lit(image, x, y) ? 1 : 0;
    }

    return n;
}

int litCount(const QImage &image)
{
    int n = 0;
    for (int y = 0; y < image.height(); ++y) {
        n += litInRow(image, y, 0, image.width());
    }

    return n;
}

// The lit pixel farthest from the centre: its distance in pixels and angle in degrees.
void peak(const QImage &image, double &dist, double &angle)
{
    const double c = image.width() / 2.0;
    dist = 0;
    angle = 0;
    for (int y = 0; y < image.height(); ++y) {
        for (int x = 0; x < image.width(); ++x) {
            const double d = std::hypot(x + 0.5 - c, y + 0.5 - c);
            if (lit(image, x, y) && d > dist) {
                dist = d;
                angle = qRadiansToDegrees(std::atan2(c - (y + 0.5), x + 0.5 - c));
            }
        }
    }
}

void testWaveform()
{
    // Grey 50 %: luma 0.5, one row.
    const QImage grey = waveform(filled(QColor(128, 128, 128)), WaveMode::Luma, kColors, kWave);
    const int row = kWave.height() - 1 - qRound(128 / 255.0 * (kWave.height() - 1));
    check(litInRow(grey, row, 0, kWave.width()) == kWave.width(), "grey fills its row");
    check(litCount(grey) == kWave.width(), "grey lights only that row");

    // Half red, half blue: the red pane is high on the left half only.
    QImage split = filled(Qt::blue);
    for (int y = 0; y < split.height(); ++y) {
        for (int x = 0; x < split.width() / 2; ++x) {
            split.setPixelColor(x, y, Qt::red);
        }
    }
    const QImage parade = waveform(split, WaveMode::Parade, kColors, kWave);
    const int third = kWave.width() / 3;
    check(litInRow(parade, 0, 0, third / 2) == third / 2, "red pane high in first half");
    check(litInRow(parade, 0, third / 2 + 1, third) == 0, "red pane not high in second half");
    check(litInRow(parade, 0, 2 * third + third / 2 + 1, 3 * third) == third - third / 2 - 1, "blue pane high in second half");
    check(qRed(parade.pixel(0, 0)) > 0 && qBlue(parade.pixel(0, 0)) == 0, "red pane drawn red");

    const QImage red = waveform(split, WaveMode::Red, kColors, kWave);
    check(litInRow(red, 0, 0, kWave.width() / 2 - 1) == kWave.width() / 2 - 1, "red mode spans the width");
}

void testScope()
{
    double dist = 0;
    double angle = 0;
    const double half = kScope / 2.0;

    const QImage grey = vectorscope(filled(QColor(128, 128, 128)), kColors, kScope, 1, Bright::Normal);
    peak(grey, dist, angle);
    check(dist < 2, "grey sits at the centre");

    // 75 % red: Cb -0.0859, Cr 0.375: radius 0.3847, which is 0.769 of chroma 0.5; angle 102.9 degrees.
    const QImage red = vectorscope(filled(QColor(191, 0, 0)), kColors, kScope, 1, Bright::Normal);
    peak(red, dist, angle);
    check(std::abs(dist - 0.769 * half) < 2, "75 % red radius");
    check(std::abs(angle - 102.9) < 1.5, "red angle");

    // Gain 2 doubles the distance (40 % red, so both stay inside).
    double dist1 = 0;
    double dist2 = 0;
    const QImage low1 = vectorscope(filled(QColor(102, 0, 0)), kColors, kScope, 1, Bright::Normal);
    const QImage low2 = vectorscope(filled(QColor(102, 0, 0)), kColors, kScope, 2, Bright::Normal);
    peak(low1, dist1, angle);
    peak(low2, dist2, angle);
    check(dist1 > 10 && std::abs(dist2 - 2 * dist1) < 3, "gain 2 doubles the distance");

    // 100 % red: radius 1.026 of chroma 0.5, outside the circle at gain 1 (the square holds 1.41).
    const QImage full = vectorscope(filled(Qt::red), kColors, kScope, 1, Bright::Normal);
    peak(full, dist, angle);
    check(std::abs(dist - 1.026 * half) < 2, "100 % red radius");

    const QImage dim = vectorscope(filled(QColor(191, 0, 0)), kColors, kScope, 1, Bright::Normal);
    const QImage bright = vectorscope(filled(QColor(191, 0, 0)), kColors, kScope, 1, Bright::Double);
    int most = 0;
    for (int y = 0; y < kScope; ++y) {
        for (int x = 0; x < kScope; ++x) {
            if (qAlpha(dim.pixel(x, y)) > 0) {
                check(qAlpha(bright.pixel(x, y)) >= qAlpha(dim.pixel(x, y)), "bright is not dimmer");
                most = std::max(most, qAlpha(dim.pixel(x, y)));
            }
        }
    }
    check(most > 0, "scope draws something");
}

void testSpeed()
{
    // A picture with every pixel different, so no cache or run helps.
    QImage busy(kPicture, QImage::Format_RGBX8888);
    for (int y = 0; y < busy.height(); ++y) {
        for (int x = 0; x < busy.width(); ++x) {
            busy.setPixelColor(x, y, QColor(x % 256, y % 256, (x + y) % 256));
        }
    }
    QElapsedTimer timer;
    timer.start();
    waveform(busy, WaveMode::Parade, kColors, kWave);
    const double wave = timer.nsecsElapsed() / 1e6;
    timer.restart();
    vectorscope(busy, kColors, kScope, 1, Bright::Normal);
    const double scope = timer.nsecsElapsed() / 1e6;
    std::printf("traces: waveform %.2f ms, vectorscope %.2f ms\n", wave, scope);
    check(wave < kLimitMs, "waveform under 50 ms");
    check(scope < kLimitMs, "vectorscope under 50 ms");
}

// On the Pixel 4 the traces took ~18 % of the Qt thread (15.12.2026): they run off it now, and a
// picture that comes while one is drawn is dropped.
void testWorker()
{
    TraceWorker worker;
    QSemaphore hold;
    int done = 0;
    const auto work = [&hold] { hold.acquire(); };
    const auto after = [&done] { done++; };

    check(worker.submit(work, after), "the first picture is taken");
    check(!worker.submit(work, after), "one that comes while it is drawn is dropped");
    check(done == 0, "the caller does not wait for the drawing");

    hold.release();
    for (int i = 0; i < 100 && done == 0; ++i) {
        QCoreApplication::processEvents(QEventLoop::AllEvents, 10);
        QThread::msleep(5);
    }
    check(done == 1, "the result comes back on the caller's thread");
    check(worker.submit([] {}, after), "free again after it");
}

} // namespace

int main(int argc, char *argv[])
{
    QCoreApplication app(argc, argv);
    testWaveform();
    testScope();
    testSpeed();
    testWorker();

    return failures == 0 ? 0 : 1;
}
