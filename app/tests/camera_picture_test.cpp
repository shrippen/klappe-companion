// The light meter's picture (platform/camera_picture.h). Built and run with the desktop app
// (CMakeLists.txt): a failure fails the build.
#include "camera_picture.h"

#include <QElapsedTimer>
#include <QVideoFrameFormat>
#include <algorithm>
#include <cmath>
#include <cstdio>

namespace {

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL camera_picture: %s\n", what);
        failures++;
    }
}

constexpr int kColumns = 32;
constexpr int kRows = 24;
constexpr QSize kSmall{640, 480};
constexpr QSize kLarge{1440, 1080};
using Format = QVideoFrameFormat::PixelFormat;

// What the camera's chip does: between the points of the curve straight lines.
double encoded(double light)
{
    static const std::vector<float> c = CameraPicture::toneCurve();
    for (size_t i = 2; i < c.size(); i += 2) {
        if (light <= c[i]) {
            return c[i - 1] + (light - c[i - 2]) / (c[i] - c[i - 2]) * (c[i + 1] - c[i - 1]);
        }
    }
    return 1;
}

// A frame of linear red, green and blue (0 to 1), the left half at `left` of the light.
QVideoFrame frameOf(QSize size, Format kind, double red, double green, double blue, double left = 1)
{
    QVideoFrame frame(QVideoFrameFormat(size, kind));
    frame.map(QVideoFrame::WriteOnly);
    for (int y = 0; y < size.height(); ++y) {
        for (int x = 0; x < size.width(); ++x) {
            const double share = x < size.width() / 2 ? left : 1;
            const double r = 255 * encoded(red * share);
            const double g = 255 * encoded(green * share);
            const double b = 255 * encoded(blue * share);
            const double luma = 0.299 * r + 0.587 * g + 0.114 * b;
            const uchar cb = uchar(std::lround(std::min(255.0, 128 + (b - luma) / 1.772)));
            const uchar cr = uchar(std::lround(std::min(255.0, 128 + (r - luma) / 1.402)));
            frame.bits(0)[y * frame.bytesPerLine(0) + x] = uchar(std::lround(luma));
            if (kind == Format::Format_YUV420P) {
                frame.bits(1)[y / 2 * frame.bytesPerLine(1) + x / 2] = cb;
                frame.bits(2)[y / 2 * frame.bytesPerLine(2) + x / 2] = cr;
                continue;
            }
            uchar *pair = frame.bits(1) + y / 2 * frame.bytesPerLine(1) + x / 2 * 2;
            pair[0] = kind == Format::Format_NV12 ? cb : cr;
            pair[1] = kind == Format::Format_NV12 ? cr : cb;
        }
    }
    frame.unmap();

    return frame;
}

void testCurve()
{
    const std::vector<float> c = CameraPicture::toneCurve();
    check(c.size() == 128 && c[0] == 0 && c[1] == 0 && c[126] == 1 && c[127] == 1, "64 points from black to white");
    for (size_t i = 0; i < c.size(); i += 2) {
        check(std::abs(c[i] - double(i / 2) / 63) < 1e-6, "evenly spread, as the Pixel 4 takes them");
    }
    for (const double light : {0.0, 0.001, 0.01, 0.18, 0.5, 1.0}) {
        check(std::abs(CameraPicture::light(encoded(light)) - light) < 1e-6, "the way back is exact");
    }
}

void testSize()
{
    const std::vector<QSize> sizes{{4032, 3024}, {1440, 1080}, {640, 480}, {1920, 1440}, {1280, 960}};
    check(CameraPicture::sizeFor(sizes, 1080) == QSize(1440, 1080), "one to one with the screen");
    check(CameraPicture::sizeFor(sizes, qRound(393 * 2.75)) == QSize(1440, 1080), "the Pixel 4's rows, rounded by Qt");
    check(CameraPicture::sizeFor(sizes, qRound(309 * 3.5)) == QSize(1440, 1080), "and those of a denser screen");
    check(CameraPicture::sizeFor(sizes, 1000) == QSize(1440, 1080), "never below the screen");
    check(CameraPicture::sizeFor(sizes, 9999) == QSize(4032, 3024), "the largest when none is enough");
    check(!CameraPicture::sizeFor({}, 1080).isValid(), "none without sizes");
}

// The session measures linear light: half the light must read as half.
void testGrid()
{
    for (const Format kind : {Format::Format_NV12, Format::Format_NV21, Format::Format_YUV420P}) {
        for (const QSize size : {kSmall, kLarge}) {
            const std::vector<double> cells = CameraPicture::grid(frameOf(size, kind, 0.2, 0.5, 0.1, 0.5), kColumns, kRows);
            check(cells.size() == size_t(kColumns * kRows * 3), "every cell");
            const double *dim = cells.data();
            const double *full = cells.data() + (kColumns - 1) * 3;
            const double luma = 255 * (0.299 * 0.2 + 0.587 * 0.5 + 0.114 * 0.1);
            check(std::abs(full[0] / luma - 1) < 0.02, "the light is linear");
            check(std::abs(dim[0] / full[0] - 0.5) < 0.01, "half the light is half");
            check(std::abs(full[2] - (128 + (255 * 0.2 - luma) / 1.402)) < 1.5, "red is kept");
            check(std::abs(full[1] - (128 + (255 * 0.1 - luma) / 1.772)) < 1.5, "blue is kept");
        }
    }
    check(CameraPicture::grid(QVideoFrame(), kColumns, kRows).empty(), "no picture, no cells");
}

void testSample()
{
    const QImage image = CameraPicture::sample(frameOf(kLarge, Format::Format_NV21, 1, 0, 0), 320);
    check(image.size() == QSize(320, 240), "small");
    const QColor color = image.pixelColor(100, 100);
    check(color.red() > 250 && color.green() < 5 && color.blue() < 5, "red is red");
    check(CameraPicture::sample(QVideoFrame(), 320).isNull(), "no picture, no sample");
}

// A picture as large as the screen must not cost the measuring more than a small one.
void testSpeed()
{
    const auto ms = [](QSize size) {
        const QVideoFrame frame = frameOf(size, Format::Format_NV21, 0.2, 0.5, 0.1);
        QElapsedTimer timer;
        timer.start();
        for (int i = 0; i < 10; ++i) {
            CameraPicture::grid(frame, kColumns, kRows);
        }
        return timer.nsecsElapsed() / 1e7;
    };
    const double small = ms(kSmall);
    const double large = ms(kLarge);
    std::printf("camera_picture: grid %.2f ms at 640x480, %.2f ms at 1440x1080\n", small, large);
    check(large < 3 * small + 1, "the cost does not grow with the picture");
}

} // namespace

int main()
{
    testCurve();
    testSize();
    testGrid();
    testSample();
    testSpeed();

    return failures == 0 ? 0 : 1;
}
