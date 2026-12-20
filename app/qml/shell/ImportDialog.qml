import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// A backup was picked: it is merged into the data, or replaces it once confirmed (LF-61).
// The dialog is made at its first `open()`, not with the page (NF-08).
Item {
    id: root

    // Takes no place in a layout; the dialog shows on the overlay.
    visible: false

    // The picked file's name in the outbox (from Platform.copyIn).
    property string file: ""

    // The dialog once it is made, else null.
    readonly property var dialog: loader.item

    // Before the data is changed: pages that show it step back.
    signal aboutToRun()
    // The bridge's answer ({ off: [names of fields off by a key clash] }), null when it failed.
    signal done(var result)

    function open() {
        loader.active = true
        loader.item.open()
    }

    Loader {
        id: loader

        active: false

        sourceComponent: KanteDialog {
            id: dialog

            function run(mode) {
                dialog.close()
                // A file that is no backup: the bridge says so, the pages stay as they are.
                if (!Shell.checkBackup(root.file)) {
                    return
                }

                root.aboutToRun()
                root.done(Data.parse(Shell.importFile(root.file, mode)))
            }

            parent: QQC2.Overlay.overlay
            anchors.centerIn: parent
            modal: true
            size: KanteDialog.Size.Small
            title: Texts.t("ui.import")
            standardButtons: QQC2.Dialog.Cancel
            rejectText: Texts.t("ui.cancel")

            ColumnLayout {
                width: parent.width
                spacing: KanteStyle.unit(8)

                QQC2.Label {
                    Layout.fillWidth: true
                    text: Texts.t("ui.import.merge_ask")
                    wrapMode: Text.Wrap
                    color: KanteStyle.textColor
                }
                KanteButton {
                    Layout.fillWidth: true
                    size: KanteButton.Size.Large
                    text: Texts.t("ui.import.merge")
                    onClicked: dialog.run("merge")
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    Layout.topMargin: KanteStyle.unit(8)
                    text: Texts.t("ui.import.ask")
                    wrapMode: Text.Wrap
                    color: KanteStyle.textColor
                }
                KanteButton {
                    Layout.fillWidth: true
                    size: KanteButton.Size.Large
                    destructive: true
                    text: Texts.t("ui.import.replace")
                    onClicked: dialog.run("replace")
                }
            }
        }
    }
}
