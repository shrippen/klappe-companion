import QtQuick
import Companion.Bridge
import Companion.Platform
import "media.js" as Media

// Keeps what the platform's camera and microphone bring (LF-79): a photo is made ready and
// attached, a voice note attached, each to the take or splat it was asked for. Made once by
// Main.qml (the module's `keeper`), so a note that ends after its page is gone is not lost, and
// back right after the shutter keeps the photo. `owner` is the opaque key Capture was given;
// only this module's (media.js) are taken.
// `error`: the last photo asked for did not come (a catalogue key); the next one clears it.
QtObject {
    id: keeper

    property string error: ""

    readonly property Connections capture: Connections {
        target: Capture

        function onPhotoTaken(file, meta, owner) {
            const id = Media.ownerId(owner)
            if (id !== "") {
                keeper.error = ""
                Vfx.keepPhoto(id, file, meta)
            }
        }
        // Told on whatever page shows by now: it may be another take's.
        function onPhotoLost(owner) {
            if (Media.ownerId(owner) !== "") {
                // Empty first: the same failure once more is told once more.
                keeper.error = ""
                keeper.error = "ui.error.photo_lost"
            }
        }
        function onVoiceTaken(file, owner) {
            const id = Media.ownerId(owner)
            if (id !== "") {
                Vfx.attachMedia(id, Media.VOICE, file)
            }
        }
    }
}
