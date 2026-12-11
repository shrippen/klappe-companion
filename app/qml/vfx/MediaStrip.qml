import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell/data.js" as Data
import "media.js" as Media
import "../shell"

// The photos and voice notes of a take or splat (LF-79): "Foto" (and "Sprachnotiz" on a take)
// and one chip for each kept medium. A tap on a chip opens the file in the phone's gallery or
// player; the cross deletes it, and a toast takes the delete back. On the desktop "Foto" picks an
// image file instead of opening the camera, and there is no voice note.
//
//   Foto ──► CameraPage ──photoTaken──► MediaKeeper ──► keepPhoto      (phone)
//   Foto ──► file dialog ──► Platform.copyIn ──► keepPhoto             (desktop)
//   Sprachnotiz ──► Capture.startVoice(owner) ──voiceTaken──► MediaKeeper ──► attachMedia
// The keeper (made once by Main.qml) keeps what Capture brings, so a note or photo is not lost
// when this page is gone. A voice note is stopped when the take shown changes, or the page is left or gone.
ColumnLayout {
    id: strip

    objectName: "mediaStrip"

    // The take or splat the media belong to.
    property string owner: ""
    // As the page shows it, e.g. "12/1 T4": the camera says what the photo is for.
    property string ownerName: ""
    // `media` of its view: [{ id, kind, file, time }].
    property var media: []
    // A voice note is allowed (a take, not a splat).
    property bool voice: false
    // The strip has started a voice note and waits for its end (to tell a failure).
    property bool voiceAsked: false
    // The take or splat it was asked for.
    property string askedFor: ""
    property string note: ""
    // The person did not allow the microphone: their choice, no error (QA Q4-13).
    property bool refused: false
    readonly property string micDenied: "ui.error.mic_denied"

    // The toasts stand above this item (the page's main buttons), so that a tap meant for those
    // never meets one.
    property Item above: null

    // The toast that takes a delete back, and the one that tells a kept photo.
    readonly property alias undo: undoToast
    readonly property alias kept: keptToast
    readonly property bool canVoice: strip.voice && Capture.canCapture
    // The running recording is for the take or splat shown here, not for another.
    readonly property bool recordingHere: strip.canVoice && Capture.recording && Capture.voiceOwner === strip.ownerKey
    readonly property bool recordingElsewhere: Capture.recording && !strip.recordingHere
    // What Capture is given and gives back: the module's name with the id (media.js).
    readonly property string ownerKey: Media.ownerKey(strip.owner)
    readonly property var mimes: {
        const mimes = {}
        mimes[Media.PHOTO] = "image/jpeg"
        mimes[Media.VOICE] = "audio/mp4"
        return mimes
    }
    readonly property int secondsPerMinute: 60

    spacing: KanteStyle.unit(4)

    function takePhoto() {
        strip.note = ""
        if (!Capture.canCapture) {
            picker.open()
            return
        }
        // A note still waiting (for the permission, or for the camera to close) is not wanted now.
        strip.endNote()
        // Asked here, not in the page: Qt refuses a permission request made while a page is made
        // if an accessibility service is on.
        Capture.openCamera(strip.ownerKey)
        strip.Window.window.pages.open("vfx/CameraPage", { owner: strip.owner, ownerName: strip.ownerName })
    }

    function startVoice() {
        strip.note = ""
        strip.voiceAsked = true
        strip.askedFor = strip.owner
        // A camera page just left closes it a moment later (CameraPage); the note must not run
        // in the same session then.
        Capture.closeCamera()
        Capture.startVoice(strip.ownerKey)
    }

    // The note ends here, or a start still waiting for the permission is cancelled; the keeper
    // attaches a note that was running to the one it began on.
    function endNote() {
        if (!strip.voiceAsked) {
            return
        }
        strip.voiceAsked = false
        Capture.stopVoice()
    }

    // Another take or splat is shown.
    onOwnerChanged: {
        if (strip.askedFor !== strip.owner) {
            strip.endNote()
        }
    }

    // Another tab shows.
    onVisibleChanged: {
        if (!strip.visible) {
            strip.endNote()
        }
    }

    Component.onDestruction: strip.endNote()

    function clock(seconds) {
        const rest = seconds % strip.secondsPerMinute
        return Math.floor(seconds / strip.secondsPerMinute) + ":" + (rest < 10 ? "0" : "") + rest
    }

    function chipText(item) {
        const key = item.kind === Media.VOICE ? "ui.media.chip_voice" : "ui.media.chip_photo"
        const text = Data.fill(Texts.t(key), [item.time_text])
        return item.file === null ? text + " (" + Texts.t("ui.media.missing") + ")" : text
    }

    function show(item) {
        if (item.file === null) {
            return
        }
        if (!Platform.open(item.file, strip.mimes[item.kind])) {
            strip.refused = false
            strip.note = Texts.t("ui.media.open_failed")
        }
    }

    function remove(item) {
        if (!Vfx.removeMedia(item.id)) {
            return
        }
        undoToast.media = item.id
        const kind = item.kind === Media.VOICE ? "ui.media.voice" : "ui.media.photo"
        undoToast.text = Data.fill(Texts.t("ui.media.deleted"), [Texts.t(kind)])
        strip.tell(undoToast)
    }

    // Placed in the window's overlay as it shows: earlier there may be no window, and the page
    // stands still then.
    function tell(toast) {
        toast.parent = strip.QQC2.Overlay.overlay
        const top = strip.above ? toast.parent.height - strip.above.mapToItem(toast.parent, 0, 0).y : 0
        // "Undo" stays free: the photo's message stands above it.
        const below = toast === keptToast && undoToast.shown ? undoToast.height + KanteStyle.unit(8) : 0
        toast.anchors.bottomMargin = top + below + KanteStyle.unit(8)
        toast.show()
    }

    FileDialog {
        id: picker

        title: Texts.t("ui.media.photo_pick")
        fileMode: FileDialog.OpenFile
        nameFilters: ["JPEG (*.jpg *.jpeg)"]
        onAccepted: {
            const name = Platform.copyIn(picker.selectedFile)
            if (name !== "") {
                Vfx.keepPhoto(strip.owner, name, "{}")
            }
        }
    }

    // The chip of a photo may lie out of sight (QA round 4, recheck).
    Connections {
        target: Vfx

        function onPhotoKept(ownerId, file, id) {
            if (id !== "" && ownerId === strip.owner) {
                strip.tell(keptToast)
            }
        }
    }

    // The strip that asked tells a failure; a note that ended well is the keeper's.
    Connections {
        target: Capture

        function onVoiceTaken(file, owner) {
            if (owner === strip.ownerKey) {
                strip.voiceAsked = false
            }
        }
        function onFailed(key) {
            if (strip.voiceAsked) {
                strip.voiceAsked = false
                strip.note = Texts.t(key)
                strip.refused = key === strip.micDenied
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)

        KanteButton {
            objectName: "photoButton"
            visible: !strip.recordingHere
            Layout.preferredHeight: KanteStyle.unit(48)
            text: Texts.t("ui.media.photo")
            onClicked: strip.takePhoto()
        }
        KanteButton {
            objectName: "voiceButton"
            visible: strip.canVoice && !strip.recordingHere && !strip.recordingElsewhere
            Layout.preferredHeight: KanteStyle.unit(48)
            text: Texts.t("ui.media.voice")
            onClicked: strip.startVoice()
        }

        // While a voice note runs: the time, and the one button that ends it.
        Text {
            objectName: "recordingTime"
            visible: strip.recordingHere
            Layout.fillWidth: true
            // "● 0:06 / 2:00" would not fit next to the stop button with its label.
            text: strip.clock(Capture.seconds) + " / " + strip.clock(Capture.voiceMaxSeconds)
            color: KanteStyle.negativeTextColor
            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
            Accessible.name: Texts.t("ui.media.recording")
        }
        KanteButton {
            objectName: "stopButton"
            visible: strip.recordingHere
            Layout.preferredHeight: KanteStyle.unit(48)
            emphasis: KanteButton.Emphasis.Primary
            text: Texts.t("ui.media.voice_stop")
            onClicked: Capture.stopVoice()
        }
        Item {
            visible: !strip.recordingHere
            Layout.fillWidth: true
        }
    }

    Flow {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(6)

        Repeater {
            model: strip.media

            Row {
                id: chip

                required property var modelData

                objectName: "mediaChip"
                spacing: 0

                CutButton {
                    objectName: "mediaOpen"
                    implicitHeight: KanteStyle.unit(48)
                    implicitWidth: label.implicitWidth + KanteStyle.unit(20)
                    color: KanteStyle.tint1Color
                    edge: chip.modelData.file === null ? KanteStyle.warningColor : "transparent"
                    accessibleName: label.text
                    onClicked: strip.show(chip.modelData)

                    Text {
                        id: label

                        anchors.centerIn: parent
                        text: strip.chipText(chip.modelData)
                        color: KanteStyle.textColor
                        font: KanteStyle.labelFont()
                    }
                }
                CutButton {
                    objectName: "mediaRemove"
                    implicitWidth: KanteStyle.unit(48)
                    implicitHeight: KanteStyle.unit(48)
                    color: KanteStyle.tint1Color
                    accessibleName: Texts.t("ui.media.remove")
                    onClicked: strip.remove(chip.modelData)

                    Text {
                        anchors.centerIn: parent
                        text: "✕"
                        color: KanteStyle.mutedTextColor
                        font: KanteStyle.labelFont()
                    }
                }
            }
        }
    }

    Text {
        objectName: "mediaNote"
        visible: strip.note !== ""
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
        text: strip.note
        color: strip.refused ? KanteStyle.mutedTextColor : KanteStyle.negativeTextColor
        font: KanteStyle.labelFont()
    }

    // The page with the strip is popped (it stays made, and visible, for good: the page cache and
    // the stack keep it): the note ends, and the toast, which lives in the window's overlay, goes.
    Connections {
        target: strip.Window.window ? strip.Window.window.pageStack : null
        function onPageRemoved(page) {
            if (Data.within(strip, page)) {
                strip.endNote()
                undoToast.hide()
                keptToast.hide()
            }
        }
    }

    // Not a child of the layout (it would manage the toast): a wrapper holds it until the toast
    // moves to the window's overlay.
    Item {
        visible: false
        Layout.preferredWidth: 0
        Layout.preferredHeight: 0

        // As the take page's fill offer: on set the hands are often busy.
        KanteToast {
            id: undoToast

            objectName: "mediaUndo"

            property string media: ""

            anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
            anchors.bottom: parent ? parent.bottom : undefined
            width: parent ? Math.min(implicitWidth, parent.width - 2 * KanteStyle.unit(16)) : implicitWidth
            life: 10000
            actionText: Texts.t("ui.trash.undo")
            onActionTriggered: Vfx.restoreMedia(undoToast.media)
        }
        KanteToast {
            id: keptToast

            anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
            anchors.bottom: parent ? parent.bottom : undefined
            width: parent ? Math.min(implicitWidth, parent.width - 2 * KanteStyle.unit(16)) : implicitWidth
            kind: KanteToast.Kind.Ok
            text: Texts.t("ui.media.kept")
        }
    }
}
