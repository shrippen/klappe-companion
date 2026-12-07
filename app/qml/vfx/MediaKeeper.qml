import QtQuick
import Companion.Bridge
import Companion.Platform

// Keeps what the platform's camera and microphone bring (LF-79): a photo is made ready and
// attached, a voice note attached, each to the take or splat it was asked for. Made once by
// Main.qml (the module's `keeper`), so a note that ends after its page is gone is not lost, and
// back right after the shutter keeps the photo. `owner` is the opaque id Capture was given.
Connections {
    target: Capture

    function onPhotoTaken(file, meta, owner) {
        Vfx.keepPhoto(owner, file, meta)
    }
    function onVoiceTaken(file, owner) {
        Vfx.attachMedia(owner, "voice", file)
    }
}
