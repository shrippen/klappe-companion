// What the viewfinder holds when it is told to stand still (platform/automatic_light.h). Runs with the
// build: a failure fails it.
#include "automatic_light.h"

#include <cmath>
#include <cstdio>

namespace {

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL automatic_light: %s\n", what);
        failures++;
    }
}

bool near(double a, double b)
{
    return std::abs(a - b) < 0.01;
}

// Review of #201: held right after a turn of the wheel, the stops were taken off a picture still
// made without them, and the exposure held was dark by as many.
void heldIsWhatTheAutomaticSettledOn()
{
    AutomaticLight camera;
    check(!camera.light(), "nothing before a picture");
    camera.saw(700, 0, false);
    check(near(*camera.light(), 700), "the first on its way is better than none");
    camera.saw(750, 0, false);
    check(near(*camera.light(), 750), "until one is there, the last is the nearest");
    camera.saw(800, 0, true);
    camera.saw(800, 3, false);
    check(near(*camera.light(), 800), "on its way to three stops more");
    camera.saw(6400, 3, true);
    check(near(*camera.light(), 800), "there, without the stops");
}

// Pixel 4, 16.12.2026: the Sucher opened again with "FEST" stayed black in a dim room. After a second
// the camera was still on its way, and that was held.
void aCameraStillSearchingIsNotHeld()
{
    Metering dim;
    for (int i = 0; i < 2 * Metering::Least; ++i) {
        dim.saw(false);
    }
    check(!dim.done(), "held before it found its light");
    check(dim.saw(true) && dim.done(), "the first picture it settled on");
    check(!dim.saw(true), "said once");

    Metering bright;
    for (int i = 1; i < Metering::Least; ++i) {
        check(!bright.saw(true), "a second goes by first");
    }
    check(bright.saw(true), "settled all along");

    Metering quick;
    check(!quick.saw(true), "what it says of its first picture is of the one before");

    Metering silent;
    for (int i = 0; i < Metering::Most; ++i) {
        silent.saw(false);
    }
    check(silent.done(), "a camera that never says so");
}

// Review of #216: the light changed right after the camera had settled (the phone taken up); the one
// before was held.
void aCameraSearchingAgainHasNotSettled()
{
    AutomaticLight light;
    light.saw(50, 0, true);
    light.saw(500, 0, false);
    check(!light.settled(), "on its way to another light");
    light.saw(500, 0, true);
    check(light.settled() && light.light() == 500, "found it");
}

} // namespace

int main()
{
    heldIsWhatTheAutomaticSettledOn();
    aCameraStillSearchingIsNotHeld();
    aCameraSearchingAgainHasNotSettled();

    return failures == 0 ? 0 : 1;
}
