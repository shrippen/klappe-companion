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

    function ready() {
        actions.target = actions.make ? actions.make() : actions.path
        return actions.target !== ""
    }

    Layout.fillWidth: true
    spacing: KanteStyle.unit(8)

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    FileDialog {
        id: dialog

        fileMode: FileDialog.SaveFile
        currentFolder: StandardPaths.standardLocations(StandardPaths.DocumentsLocation)[0]
        onAccepted: actions.note = Platform.copyOut(actions.target, dialog.selectedFile) ? actions.tr("ui.saved") : actions.tr("ui.save.failed")
    }

    KanteButton {
        visible: Platform.canShare
        enabled: actions.make !== null || actions.path !== ""
        Layout.fillWidth: true
        size: KanteButton.Size.Large
        emphasis: KanteButton.Emphasis.Primary
        text: actions.shareText !== "" ? actions.shareText : actions.tr("ui.share")
        onClicked: actions.note = actions.ready() && Platform.share(actions.target, actions.mime) ? "" : actions.tr("ui.share.failed")
    }
    KanteButton {
        enabled: actions.make !== null || actions.path !== ""
        Layout.fillWidth: true
        size: KanteButton.Size.Large
        text: actions.tr("ui.save.folder")
        onClicked: {
            if (!actions.ready()) {
                actions.note = actions.tr("ui.save.failed")
                return
            }
            dialog.selectedFile = dialog.currentFolder + "/" + encodeURIComponent(actions.fileName)
            dialog.open()
        }
    }
    QQC2.Label {
        visible: actions.note !== ""
        Layout.fillWidth: true
        text: actions.note
        color: KanteStyle.mutedTextColor
        wrapMode: Text.Wrap
    }
}
