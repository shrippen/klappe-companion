import QtCore
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform

// A finished file in the outbox: hand it to the share dialog (where the device has one) or save a
// copy into a folder the user picks. The page connects the bridge's path with the platform.
ColumnLayout {
    id: actions

    // The file in the outbox, its name for the save dialog, its media type.
    property string path: ""
    property string fileName: ""
    property string mime: "application/octet-stream"
    // What the last try said: "" until one was made.
    property string note: ""
    // Makes the file on the tap and returns its path ("" if it failed): the share sheet then opens
    // at once (LF-60). Without it the buttons work on `path`.
    property var make: null
    // The file a tap works on: freshly made, else `path`.
    property string target: ""
    // The share button's text; "" is the catalogue's "Teilen".
    property string shareText: ""

    // Without its buttons a page's own asks for `handOn()`; only the note shows.
    property bool buttons: true

    // A file was handed to the share dialog or saved into a folder.
    signal finished()

    function ready() {
        actions.target = actions.make ? actions.make() : actions.path
        return actions.target !== ""
    }

    function share() {
        const shared = actions.ready() && Platform.share(actions.target, actions.mime)
        actions.note = shared ? "" : Texts.t("ui.share.failed")
        if (shared) {
            actions.finished()
        }
    }

    function save() {
        if (!actions.ready()) {
            actions.note = Texts.t("ui.save.failed")
            return
        }
        // What it says is of the file before.
        actions.note = ""
        dialog.selectedFile = dialog.currentFolder + "/" + encodeURIComponent(actions.fileName)
        dialog.open()
    }

    // The share dialog where the device has one, else a folder.
    function handOn() {
        if (Platform.canShare) {
            actions.share()
            return
        }
        actions.save()
    }

    Layout.fillWidth: true
    spacing: KanteStyle.unit(8)

    FileDialog {
        id: dialog

        fileMode: FileDialog.SaveFile
        currentFolder: StandardPaths.standardLocations(StandardPaths.DocumentsLocation)[0]
        onAccepted: {
            const saved = Platform.copyOut(actions.target, dialog.selectedFile)
            actions.note = saved ? Texts.t("ui.saved") : Texts.t("ui.save.failed")
            if (saved) {
                actions.finished()
            }
        }
    }

    KanteButton {
        visible: actions.buttons && Platform.canShare
        enabled: actions.make !== null || actions.path !== ""
        Layout.fillWidth: true
        size: KanteButton.Size.Large
        emphasis: KanteButton.Emphasis.Primary
        text: actions.shareText !== "" ? actions.shareText : Texts.t("ui.share")
        onClicked: actions.share()
    }
    KanteButton {
        visible: actions.buttons
        enabled: actions.make !== null || actions.path !== ""
        Layout.fillWidth: true
        size: KanteButton.Size.Large
        text: Texts.t("ui.save.folder")
        onClicked: actions.save()
    }
    QQC2.Label {
        visible: actions.note !== ""
        Layout.fillWidth: true
        text: actions.note
        color: KanteStyle.mutedTextColor
        wrapMode: Text.Wrap
    }
}
