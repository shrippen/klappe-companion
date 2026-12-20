// Whose photo comes and when the photo camera stops (platform/photo_turn.h). Built and run with the
// desktop app (CMakeLists.txt): a failure fails the build.
#include "photo_turn.h"

#include <cstdio>

namespace {

using Camera = PhotoTurn::Camera;

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL photo_turn: %s\n", what);
        failures++;
    }
}

PhotoTurn opened()
{
    PhotoTurn turn;
    turn.open();
    return turn;
}

void aPageLeftStopsTheCamera()
{
    PhotoTurn turn = opened();
    check(turn.close() == Camera::Stop, "the camera stops as the page goes");
}

void aPhotoOnItsWayKeepsTheCamera()
{
    PhotoTurn turn = opened();
    turn.asked({1, "take", "a.jpg"});
    check(turn.close() == Camera::Stay, "the camera stays until the photo is there");
    const PhotoTurn::Came came = turn.came();
    check(came.camera == Camera::Stop, "then it stops");
    check(came.photo.owner == "take" && came.photo.file == "a.jpg", "the photo is its take's");
}

void anOpenPageKeepsTheCamera()
{
    PhotoTurn turn = opened();
    turn.asked({1, "take", "a.jpg"});
    check(turn.came().camera == Camera::Stay, "the page is open: its camera stays");
}

// Review of #157: the phone locked right after the shutter, the photo never came.
void aLostPhotoIsNotWaitedFor()
{
    PhotoTurn turn = opened();
    turn.asked({1, "take", "a.jpg"});
    turn.close();
    const std::optional<PhotoTurn::Photo> lost = turn.lost();
    check(lost && lost->owner == "take", "the take hears of it");
    check(!turn.waiting(), "nothing is waited for");
    turn.open();
    check(turn.close() == Camera::Stop, "the next page leaves as ever");
}

}

int main()
{
    aPageLeftStopsTheCamera();
    aPhotoOnItsWayKeepsTheCamera();
    anOpenPageKeepsTheCamera();
    aLostPhotoIsNotWaitedFor();
    return failures == 0 ? 0 : 1;
}
