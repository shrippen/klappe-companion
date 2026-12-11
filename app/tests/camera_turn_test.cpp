// The order of camera and voice note (platform/camera_turn.h). Built and run with the desktop app
// (CMakeLists.txt): a failure fails the build.
#include "camera_turn.h"

#include <cstdio>

namespace {

int failures = 0;

void check(bool good, const char *what)
{
    if (!good) {
        std::fprintf(stderr, "FAIL camera_turn: %s\n", what);
        failures++;
    }
}

CameraTurn running()
{
    CameraTurn turn;
    turn.wanted();
    turn.started();
    return turn;
}

void noteAfterClose()
{
    CameraTurn turn = running();
    check(turn.close().stopCamera, "the camera stops as the page goes");
    check(turn.noteAsked(), "a note begins at once after that");
    check(!turn.close().stopCamera, "a second close leaves the running note alone");
}

void noteWaitsForPhoto()
{
    CameraTurn turn = running();
    turn.photoAsked();
    check(!turn.close().stopCamera, "the camera stays until the photo is there");
    check(!turn.noteAsked(), "the note waits for the camera");
    const CameraTurn::Act act = turn.photoKept();
    check(act.stopCamera && act.beginNote, "then the camera stops and the note begins");
}

// Review of #157: the phone locked right after the shutter, the photo never came. Every note
// after that waited for it, without a word.
void lostPhotoFreesTheNote()
{
    CameraTurn turn = running();
    turn.photoAsked();
    turn.close();
    turn.noteAsked();
    const CameraTurn::Act act = turn.photoLost();
    check(act.stopCamera && !act.beginNote, "a lost photo stops the camera and ends the waiting note");
    check(turn.noteAsked(), "the next note begins");
}

void lostPhotoKeepsAnOpenCamera()
{
    CameraTurn turn = running();
    turn.photoAsked();
    check(!turn.photoLost().stopCamera, "the page is open: its camera stays");
}

void droppedNoteStaysDropped()
{
    CameraTurn turn = running();
    turn.photoAsked();
    turn.close();
    turn.noteAsked();
    turn.noteDropped();
    turn.wanted();
    turn.photoKept();
    check(!turn.close().beginNote, "a dropped note does not begin after the next photo");
}

}

int main()
{
    noteAfterClose();
    noteWaitsForPhoto();
    lostPhotoFreesTheNote();
    lostPhotoKeepsAnOpenCamera();
    droppedNoteStaysDropped();
    return failures == 0 ? 0 : 1;
}
