import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell/data.js" as Data
import "../shell"

// The photos and voice notes of a take or splat (LF-79): "Foto" (and "Sprachnotiz" on a take)
// and one chip for each kept medium. A tap on a chip opens the file in the phone's gallery or
// player; the cross deletes it, and a toast takes the delete back. On the desktop "Foto" picks an
// image file instead of opening the camera, and there is no voice note.
//
//   Foto ──► CameraPage ──photoTaken──► preparePhoto + attachMedia     (phone)
//   Foto ──► file dialog ──► Platform.copyIn ──► the same              (desktop)
//   Sprachnotiz ──► Capture.startVoice ──voiceTaken──► attachMedia
ColumnLayout {
    id: strip

    objectName: "mediaStrip"

    // The take or splat the media belong to.
    property string owner: ""
    // `media` of its view: [{ id, kind, file, time }].
    property var media: []
    // A voice note is allowed (a take, not a splat).
    property bool voice: false
    // The take or splat the running recording is for: the page may show another when it ends.
    property string voiceOwner: ""
    property string note: ""

    // The toast that takes a delete back.
    readonly property alias undo: undoToast
    readonly property bool canVoice: strip.voice && Capture.canCapture
    readonly property bool recordingHere: strip.canVoice && Capture.recording
    readonly property string kindPhoto: "photo"
    readonly property string kindVoice: "voice"
    readonly property var mimes: ({ "photo": "image/jpeg", "voice": "audio/mp4" })
    readonly property int secondsPerMinute: 60
    readonly property int voiceMax: 120

    spacing: KanteStyle.unit(4)

    // The photo, as the outbox holds it, goes to the bridge: size and EXIF first, then kept.
    function keepPhoto(file, meta) {
        if (!Vfx.preparePhoto(file, meta)) {
            return
        }
        Vfx.attachMedia(strip.owner, strip.kindPhoto, file)
    }

    function takePhoto() {
        strip.note = ""
        if (!Capture.canCapture) {
            picker.open()
            return
        }
        // Asked here, not in the page: Qt refuses a permission request made while a page is made
        // if an accessibility service is on.
        Capture.openCamera()
        strip.Kirigami.PageStack.push(Qt.resolvedUrl("CameraPage.qml"), { owner: strip.owner })
    }

    function startVoice() {
        strip.note = ""
        strip.voiceOwner = strip.owner
        Capture.startVoice()
    }

    function clock(seconds) {
        const rest = seconds % strip.secondsPerMinute
        return Math.floor(seconds / strip.secondsPerMinute) + ":" + (rest < 10 ? "0" : "") + rest
    }

    function chipText(item) {
        const key = item.kind === strip.kindVoice ? "ui.media.chip_voice" : "ui.media.chip_photo"
        const text = Data.fill(Texts.t(key), [Data.clock(item.time)])
        return item.file === null ? text + " (" + Texts.t("ui.media.missing") + ")" : text
    }

    function show(item) {
        if (item.file === null) {
            return
        }
        if (!Platform.open(item.file, strip.mimes[item.kind])) {
            strip.note = Texts.t("ui.media.open_failed")
        }
    }

    function remove(item) {
        if (!Vfx.removeMedia(item.id)) {
            return
        }
        undoToast.media = item.id
        const kind = item.kind === strip.kindVoice ? "ui.media.voice" : "ui.media.photo"
        undoToast.text = Data.fill(Texts.t("ui.media.deleted"), [Texts.t(kind)])
        undoToast.show()
    }

    FileDialog {
        id: picker

        title: Texts.t("ui.media.photo_pick")
        fileMode: FileDialog.OpenFile
        nameFilters: ["JPEG (*.jpg *.jpeg)"]
        onAccepted: {
            const name = Platform.copyIn(picker.selectedFile)
            if (name !== "") {
                strip.keepPhoto(name, "{}")
            }
        }
    }

    Connections {
        target: Capture
        enabled: strip.canVoice

        function onVoiceTaken(file) {
            Vfx.attachMedia(strip.voiceOwner, strip.kindVoice, file)
            strip.voiceOwner = ""
        }
        function onFailed(key) {
            if (strip.voiceOwner !== "") {
                strip.voiceOwner = ""
                strip.note = Texts.t(key)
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
            visible: strip.canVoice && !strip.recordingHere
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
            text: strip.clock(Capture.seconds) + " / " + strip.clock(strip.voiceMax)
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
        color: KanteStyle.negativeTextColor
        font: KanteStyle.labelFont()
    }

    // As the take page's fill offer: on set the hands are often busy.
    KanteToast {
        id: undoToast

        objectName: "mediaUndo"

        property string media: ""

        // The window's overlay: `QQC2.Overlay.overlay` of the toast itself is null on the phone, where
        // the toast is made before the page is in a window.
        parent: strip.Window.window ? strip.Window.window.overlay : null
        anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
        anchors.bottom: parent ? parent.bottom : undefined
        anchors.bottomMargin: KanteStyle.unit(16)
        width: parent ? Math.min(implicitWidth, parent.width - 2 * KanteStyle.unit(16)) : implicitWidth
        life: 10000
        actionText: Texts.t("ui.trash.undo")
        onActionTriggered: Vfx.restoreMedia(undoToast.media)
    }
}
