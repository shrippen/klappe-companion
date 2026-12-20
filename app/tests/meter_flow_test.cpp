// How the light meter finds its exposure (platform/meter_flow.h), against a sensor made of numbers.
// Built and run with the desktop app (CMakeLists.txt): a failure fails the build.
#include "meter_flow.h"
#include "sensor_light.h"

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <vector>

using namespace PhoneCamera;

namespace {

using Kind = MeterFlow::Act::Kind;

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL meter_flow: %s\n", what);
        failures++;
    }
}

bool near(double a, double b)
{
    return std::abs(a - b) < 0.01;
}

// A grey wall of `bright` per unit of light, and a camera that gives a picture every 33 ms.
struct Scene {
    double bright = 0.1;
    double least = 0.01;
    double most = 100000;
    bool obeys = true;
    bool settles = true;
    double automatic = 400;

    double light = 0;
    int asks = 0;
    int pictures = 0;
    MeterFlow flow{[this](double wanted) {
        ++asks;
        const double given = std::clamp(wanted, least, most);
        light = obeys ? given : light;
        return given;
    }};

    void begin()
    {
        light = automatic;
        flow.begin();
    }

    MeterFlow::Act picture()
    {
        const double y = std::min(255.0, bright * light);
        return flow.take({y, 128, 128, y, 128, 128}, {10, light / 10, settles}, 33 * ++pictures);
    }

    // The first thing told, at most `limit` pictures on.
    MeterFlow::Act next(int limit)
    {
        for (int i = 0; i < limit; ++i) {
            if (auto act = picture(); act.kind != Kind::None) {
                return act;
            }
        }
        return {};
    }
};

void aDarkPictureGetsMoreLight()
{
    Scene s;        // 40 of 255 at the automatic exposure; it goes for 80
    s.begin();
    const auto act = s.next(60);
    check(act.kind == Kind::Checked, "it finds the exposure");
    check(near(act.full.light, 800), "twice the light");
    check(s.pictures == 20 + 3 + 3 + 6 + 6, "settled, aimed twice, checked with six pictures each");
    check(near(act.full.cells[0], 80) && near(act.half.cells[0], 40), "the check holds both pictures");
    check(near(act.half.light, 400), "the second with half the light");
    check(near(s.light, 800), "then the full light again");
}

void aClippedPictureGetsLessLight()
{
    Scene s;
    s.bright = 2;
    s.begin();
    const auto act = s.next(80);
    check(act.kind == Kind::Checked, "it finds the exposure");
    check(act.full.cells[0] > 60 && act.full.cells[0] < 106, "within 0.4 stops of 80");
}

// Within 0.4 stops of 80 it stays: each other exposure costs time.
void nearEnoughStays()
{
    Scene near35;
    near35.bright = 80 * std::exp2(-0.35) / near35.automatic;
    near35.begin();
    check(near(near35.next(60).full.light, 400), "0.35 stops off: it stays");

    Scene off45;
    off45.bright = 80 * std::exp2(-0.45) / off45.automatic;
    off45.begin();
    check(near(off45.next(60).full.light, 400 * std::exp2(0.45)), "0.45 stops off: it corrects");
}

// Above 240 the picture no longer says how bright it is: a quarter, not the 80 / 245 it shows.
void nearlyWhiteIsClipped()
{
    Scene s;
    s.bright = 245 / s.automatic;
    s.begin();
    for (int i = 0; i < 23; ++i) {
        s.picture();
    }
    check(near(s.light, 100), "245 counts as clipped");
}

// Moved by hand, in stops from what it found; the check is not (owner, 15.12.2026).
void thePersonMovesTheExposure()
{
    Scene s;        // finds 800
    s.begin();
    s.next(60);
    s.flow.shift(1);
    check(near(s.light, 1600), "a stop more");
    const auto act = s.next(10);
    check(act.kind == Kind::Frame && near(act.full.light, 1600), "measured with its own light");
    s.flow.shift(-1.0 / 3);
    check(near(s.light, 800 * std::exp2(-1.0 / 3)), "from what it found, not from the last");

    s.begin();
    const auto again = s.next(60);
    check(near(again.full.light, 800) && near(again.half.light, 400), "found and checked without it");
    check(near(s.light, 800 * std::exp2(-1.0 / 3)), "then moved again");
    s.flow.shift(0);
    check(near(s.light, 800), "and back");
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

// The time follows the mains' light, the gain does the rest; there and back it is the same.
void lightIsSplitIntoTimeAndGain()
{
    const SensorLight sensor{13600, 1000000000, 55, 7111};
    const auto dark = sensor.split(40 * 200);
    check(dark.ns == 40000000 && dark.iso == 200, "40 ms while the gain allows it");
    const auto lit = sensor.split(1000);
    check(lit.ns == 10000000 && lit.iso == 100, "10 ms");
    const auto sun = sensor.split(55);
    check(sun.ns == 1000000 && sun.iso == 55, "shorter only at the least gain");
    check(near(sensor.split(1e9).light(), 40.0 * 7111), "no more than the sensor can");
    check(near(sensor.split(8000 * std::exp2(-2) * std::exp2(2)).light(), dark.light()), "down and up again");
}

// One blown channel is enough: a green wall clips in green while its brightness looks fine.
void theBrightestChannelCounts()
{
    Scene s;
    s.begin();
    for (int i = 0; i < 20; ++i) {
        s.picture();
    }
    const int before = s.asks;
    for (int i = 0; i < 3; ++i) {
        s.flow.take({200, 30, 30, 200, 30, 30}, {10, s.light / 10, true}, 33 * ++s.pictures);
    }
    check(s.asks == before + 1 && near(s.light, 100), "a quarter of the light");
}

// A lamp in the picture is no wall, and neither are the dark corners.
void aLampIsLeftOut()
{
    Scene s;
    s.begin();
    for (int i = 0; i < 20; ++i) {
        s.picture();
    }
    std::vector<double> cells;
    for (int i = 0; i < 20; ++i) {
        cells.insert(cells.end(), {i == 0 ? 255.0 : i < 15 ? 80.0 : 10.0, 128, 128});
    }
    const int before = s.asks;
    for (int i = 0; i < 3; ++i) {
        s.flow.take(cells, {10, s.light / 10, true}, 33 * ++s.pictures);
    }
    check(s.asks == before, "the wall is at 80: no other exposure");
}

// A picture that stays blown whatever the exposure: it measures with what it has.
void itTriesSixTimes()
{
    Scene s;
    s.bright = 1000;
    s.begin();
    check(s.next(120).kind == Kind::Checked, "it goes on");
    check(s.asks == 1 + 5 + 2, "the first, five better ones, half and back");

    s.bright = 0.1;
    s.begin();
    check(near(s.next(60).full.light, 800), "begun anew it has its tries again");
}

void aSensorAtItsEndIsTaken()
{
    Scene s;
    s.bright = 0.001;
    s.most = 1000;
    s.begin();
    const auto act = s.next(80);
    check(act.kind == Kind::Checked, "it goes on with the most light there is");
    check(near(act.full.light, 1000), "at the end of the sensor");
}

// It waits for the automatic exposure, but not for ever.
void itWaitsForTheAutomatic()
{
    Scene quick;
    quick.begin();
    for (int i = 0; i < 19; ++i) {
        quick.picture();
    }
    check(quick.asks == 0, "not before 20 pictures");
    quick.picture();
    check(quick.asks == 1, "then it starts");

    Scene slow;
    slow.settles = false;
    slow.begin();
    for (int i = 0; i < 74; ++i) {
        slow.picture();
    }
    check(slow.asks == 0, "one that never settles gets 75 pictures");
    slow.picture();
    check(slow.asks == 1, "then it starts all the same");
}

void aSensorThatNeverObeysIsAnError()
{
    Scene s;
    s.begin();
    for (int i = 0; i < 20; ++i) {
        s.picture();
    }
    s.obeys = false;
    s.light = 50;
    for (int i = 0; i < 90; ++i) {
        check(s.picture().kind == Kind::None, "late pictures are waited for");
    }
    check(s.picture().kind == Kind::Disobeyed, "after 90 it gives up");
}

// The pictures on their way when the exposure changed show the old light.
void aLatePictureDoesNotCount()
{
    Scene s;
    s.bright = 0.2;     // 80 at once: no other exposure is tried
    s.begin();
    for (int i = 0; i < 23; ++i) {
        s.picture();
    }
    s.flow.take({255, 128, 128, 255, 128, 128}, {10, 80, true}, 33 * ++s.pictures);
    s.flow.take({255, 128, 128, 255, 128, 128}, {10, 40 * std::exp2(0.2), true}, 33 * ++s.pictures);
    const auto act = s.next(40);
    check(act.kind == Kind::Checked && near(act.full.cells[0], 80), "it is left out of the mean");
}

// After the first exposure asked for, some pictures of the automatic one are still on their way. The
// Pixel 4 reports nearly the same light for them but shows them 2.2 times as bright (15.12.2026):
// here at 80, where the exposure would stay.
void anAutomaticPictureDoesNotCount()
{
    Scene s;
    s.bright = 80 / 2.2 / s.automatic;
    s.begin();
    for (int i = 0; i < 20; ++i) {
        s.picture();
    }
    for (int i = 0; i < 6; ++i) {
        s.flow.take({80, 128, 128, 80, 128, 128}, {10, s.automatic / 10, true, true}, 33 * ++s.pictures);
    }
    const auto act = s.next(40);
    check(act.kind == Kind::Checked && near(act.full.light, 400 * 2.2), "the exposure is found without them");
    check(near(act.full.cells[0], 2 * act.half.cells[0]), "half the light is half as bright");
}

void itMeasuresFiveTimesASecond()
{
    Scene s;
    s.begin();
    s.next(60);
    for (int i = 0; i < 6; ++i) {
        check(s.picture().kind == Kind::None, "nothing within 200 ms");
    }
    const auto act = s.picture();
    check(act.kind == Kind::Frame && near(act.full.cells[0], 80), "then the mean");
}

void aPauseStartsTheMeanAnew()
{
    Scene s;
    s.begin();
    check(s.flow.finding(), "the exposure is looked for");
    s.next(60);
    s.picture();
    check(!s.flow.finding(), "and found");
    s.next(3);
    s.bright *= 2;
    s.flow.resume();
    s.pictures += 30;
    check(s.picture().kind == Kind::None, "one picture is no mean, however long the pause was");
    const auto act = s.next(10);
    check(act.kind == Kind::Frame && near(act.full.cells[0], 160), "only what came after the pause");
}

// Nobody measures, and the person moves the exposure: the sensor must still be seen to take it.
void aMovedExposureIsChecked()
{
    Scene s;
    s.begin();
    s.next(60);
    s.flow.shift(1);
    check(s.flow.finding(), "until the sensor took it");
    s.picture();
    check(!s.flow.finding(), "it did");
    s.obeys = false;
    s.flow.shift(2);
    check(s.next(100).kind == Kind::Disobeyed, "or never did");
}

void stoppedItStaysQuiet()
{
    Scene s;
    s.begin();
    s.next(60);
    s.flow.stop();
    check(s.next(20).kind == Kind::None, "nothing after stop");
    s.begin();
    check(s.next(60).kind == Kind::Checked, "it begins anew");
}

}

int main()
{
    lightIsSplitIntoTimeAndGain();
    heldIsWhatTheAutomaticSettledOn();
    aCameraStillSearchingIsNotHeld();
    aCameraSearchingAgainHasNotSettled();
    thePersonMovesTheExposure();
    aDarkPictureGetsMoreLight();
    aClippedPictureGetsLessLight();
    nearEnoughStays();
    nearlyWhiteIsClipped();
    theBrightestChannelCounts();
    aLampIsLeftOut();
    itTriesSixTimes();
    aSensorAtItsEndIsTaken();
    itWaitsForTheAutomatic();
    aSensorThatNeverObeysIsAnError();
    aLatePictureDoesNotCount();
    anAutomaticPictureDoesNotCount();
    itMeasuresFiveTimesASecond();
    aPauseStartsTheMeanAnew();
    aMovedExposureIsChecked();
    stoppedItStaysQuiet();
    return failures == 0 ? 0 : 1;
}
