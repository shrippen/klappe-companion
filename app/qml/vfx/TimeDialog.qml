import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// Edits one time with its date (a take's time): the same cell as a time field, in a dialog.
// The dialog is made at its first `open()`, not with the page (NF-08).
Item {
    id: root

    // Takes no place in a layout; the dialog shows on the overlay.
    visible: false

    property var row: ({})
    property string owner: ""

    signal changed(var value, string owner)

    function open() {
        loader.active = true
        loader.item.open()
    }

    Loader {
        id: loader

        active: false

        sourceComponent: KanteDialog {
            parent: QQC2.Overlay.overlay
            anchors.centerIn: parent
            modal: true
            size: KanteDialog.Size.Large
            title: root.row.label ?? ""
            standardButtons: QQC2.Dialog.Ok
            acceptText: Texts.t("ui.done")

            TimeCell {
                width: parent.width
                row: root.row
                owner: root.owner
                onCommit: (value, owner) => root.changed(value, owner)
            }
        }
    }
}
