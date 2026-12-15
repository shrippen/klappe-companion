// The bands of a Sucher still (platform/still_bands.h). Built and run with the desktop app
// (CMakeLists.txt): a failure fails the build.
#include "still_bands.h"

#include <QGuiApplication>
#include <cstdio>

namespace {

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL still_bands: %s\n", what);
        failures++;
    }
}

const QColor kPicture(200, 40, 40);
const StillBands::Look kLook{QString(), QColor(255, 255, 255), QColor(0, 0, 0, 160)};

QImage plain()
{
    QImage image(400, 300, QImage::Format_RGB32);
    image.fill(kPicture);
    return image;
}

bool darker(QColor c)
{
    return c.red() < kPicture.red() - 40;
}

void testBoth()
{
    const QImage still = StillBands::draw(plain(), "50 mm · Super 35", "Rittersaal", kLook);
    check(still.size() == QSize(400, 300), "the size stays");
    check(darker(still.pixelColor(399, 2)), "a band at the top");
    check(darker(still.pixelColor(399, 297)), "a band at the bottom");
    check(still.pixelColor(200, 150) == kPicture, "the middle is the picture");
}

void testOnlyTop()
{
    const QImage still = StillBands::draw(plain(), "50 mm", QString(), kLook);
    check(darker(still.pixelColor(399, 2)), "the top band");
    check(still.pixelColor(399, 297) == kPicture, "no band without a line");
}

void testTextShows()
{
    const QImage still = StillBands::draw(plain(), "WWWWWWWW", QString(), kLook);
    bool ink = false;
    for (int x = 0; x < 200 && !ink; ++x) {
        for (int y = 0; y < 20 && !ink; ++y) {
            ink = still.pixelColor(x, y).lightness() > 200;
        }
    }
    check(ink, "the line is written in the band");
}

// A grab of the screen carries its pixel ratio (2.75 on a Pixel 4): the bands are measured in
// the picture's pixels all the same, so the bottom one stays inside it.
void testScreenRatio()
{
    QImage picture = plain();
    picture.setDevicePixelRatio(2.75);
    const QImage still = StillBands::draw(picture, "50 mm", "Rittersaal", kLook);
    check(darker(still.pixelColor(399, 297)), "a band at the bottom of a grab");
    check(still.pixelColor(399, 40) == kPicture, "the top band as high as without the ratio");
}

} // namespace

int main(int argc, char **argv)
{
    qputenv("QT_QPA_PLATFORM", "offscreen");
    QGuiApplication app(argc, argv);

    testBoth();
    testOnlyTop();
    testTextShows();
    testScreenRatio();

    return failures == 0 ? 0 : 1;
}
