// The choice of the phone's camera for a focal length on a film format (platform/lens_choice.h).
// Built and run with the desktop app (CMakeLists.txt): a failure fails the build.
#include "lens_choice.h"

#include <cmath>
#include <cstdio>

namespace {

using namespace LensChoice;

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL lens_choice: %s\n", what);
        failures++;
    }
}

bool near(double a, double b)
{
    return std::abs(a - b) < 0.01;
}

const Format kSuper35{24.89, 18.66};

// The Pixel 4: one logical camera (main and tele), zoom 1 to 8.
const Camera kPixel4{"0", 5.64, 4.38, 1, 8};
// A phone with three lone back cameras: ultra wide, main, tele.
const Camera kWide{"2", 6.4, 2.2, 1, 4};
const Camera kMain{"0", 6.4, 5.4, 1, 8};
const Camera kTele{"3", 4.0, 10.0, 1, 4};
// A newer phone: one logical camera with every lens, from 0.5.
const Camera kAll{"0", 6.4, 5.4, 0.5, 10};

void testOneLogicalCamera()
{
    const Choice fifty = choose({kPixel4}, kSuper35, 50);
    check(fifty.id == "0", "the Pixel 4's camera");
    check(near(fifty.zoom, (5.64 / 4.38) / (24.89 / 50)), "50 mm on Super 35 is zoom 2.59");
    check(fifty.reach == Choice::Reach::Within, "within its range");

    const Choice wide = choose({kPixel4}, kSuper35, 12);
    check(near(wide.zoom, 1), "wider than the phone: zoom 1");
    check(wide.reach == Choice::Reach::TooWide, "and said so");
    check(near(wide.share, (24.89 / 19.33) / (24.89 / 12)), "the phone's 19.3 mm fill 62 % of the 12 mm");
    check(near(fifty.share, 1), "within reach it fills all");

    const Choice longest = choose({kPixel4}, kSuper35, 600);
    check(near(longest.zoom, 8), "longer than it reaches: its longest");
    check(longest.reach == Choice::Reach::TooLong, "and said so");
}

void testLoneCameras()
{
    const std::vector<Camera> phone{kMain, kWide, kTele};
    check(choose(phone, kSuper35, 14).id == "2", "14 mm needs the ultra wide");
    check(choose(phone, kSuper35, 32).id == "0", "32 mm the main lens");
    check(choose(phone, kSuper35, 85).id == "3", "85 mm the tele: less crop than the main");
    check(near(choose(phone, kSuper35, 85).zoom, (4.0 / 10.0) / (24.89 / 85)), "at its own zoom");
}

void testLogicalFirst()
{
    // The logical camera holds the ultra wide's view at 0.5; listed first, it wins the tie.
    const Choice wide = choose({kAll, kWide}, kSuper35, 12);
    check(wide.id == "0", "the logical camera reaches below 1 itself");
    check(wide.zoom < 1, "at a zoom under 1");
}

void testBackFromZoom()
{
    const double focal = focalAt(kPixel4, kSuper35, choose({kPixel4}, kSuper35, 50).zoom);
    check(near(focal, 50), "a zoom gives its focal length back");
}

void testFrameOnFilm()
{
    const double phone = 4.0 / 3;
    check(near(span(kSuper35, 0, Held::Upright, phone), 24.89), "no frame: the whole picture");
    check(near(span(kSuper35, 2.39, Held::Lying, phone), 24.89), "on its side the frame is as wide as the picture");
    check(near(span(kSuper35, 2.39, Held::Upright, phone), 24.89 * phone), "upright it is as wide as the short side");
    check(near(span(kSuper35, 1, Held::Lying, phone), 18.66 * phone), "a square takes the film's height");
    check(near(span(kSuper35, 9.0 / 16, Held::Upright, phone), 24.89), "upright for upright: a film camera on its side");
    check(near(span({36, 24}, 4.0 / 3, Held::Lying, phone), 32), "4 : 3 out of full frame is 32 mm wide");
}

void testMeasuredFocal()
{
    check(near(measuredFocal(4.38, 5.6448, 4032, 3218.6), 4.506), "the Pixel 4's main lens as measured");
    check(near(measuredFocal(4.38, 5.6448, 4032, 0), 4.38), "not told");
    check(near(measuredFocal(4.38, 5.6448, 4032, 9000), 4.38), "a wrong entry");
}

void testWidest()
{
    // Review of #199: upright in 2.39 : 1 the Pixel 4 reaches 26.5 mm on Super 35, not 18.
    const Camera main{"0", 5.6448, 4.506, 1, 8};
    const Camera wide{"2", 5.6448, 2.2, 1, 4};
    const Format upright{span(kSuper35, 2.39, Held::Upright, 4.0 / 3), kSuper35.heightMm};
    check(near(widest({main}, upright), 26.49), "the main lens alone");
    check(widest({main, wide}, upright) < 18, "the wide one reaches further");
    check(widest({}, upright) == 0, "no camera");
}

void testNoCamera()
{
    check(choose({}, kSuper35, 50).id.empty(), "no camera, no choice");
    check(choose({kPixel4}, Format{}, 50).id == "0", "an empty format still shows the camera");
}

} // namespace

int main()
{
    testOneLogicalCamera();
    testLoneCameras();
    testLogicalFirst();
    testBackFromZoom();
    testFrameOnFilm();
    testMeasuredFocal();
    testWidest();
    testNoCamera();

    return failures == 0 ? 0 : 1;
}
