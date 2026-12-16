import QtQuick
import QtQuick.Controls as QQC2
import Kante
import Companion.Bridge

// "Delete this?": a removal is asked before it happens. The title and the accept button say
// "Löschen" unless the caller names them (joining asks the same way, LF-05).
// The dialog is made at its first `open()`, not with the page (NF-08).
Item {
    id: root

    // Takes no place in a layout; the dialog shows on the overlay.
    visible: false

    property string question: ""
    // What the dialog and its accept button are called; empty is "Löschen".
    property string heading: ""

    readonly property bool shown: dialog.item?.opened ?? false

    signal accepted()

    function open() {
        dialog.active = true
        dialog.item.open()
    }

    function close() {
        dialog.item?.close()
    }

    Loader {
        id: dialog

        active: false

        sourceComponent: KanteDialog {
            parent: QQC2.Overlay.overlay
            anchors.centerIn: parent
            modal: true
            destructive: true
            size: KanteDialog.Size.Small
            title: root.heading !== "" ? root.heading : Texts.t("ui.delete")
            standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
            acceptText: root.heading !== "" ? root.heading : Texts.t("ui.delete")
            rejectText: Texts.t("ui.cancel")
            onAccepted: root.accepted()

            QQC2.Label {
                width: parent.width
                text: root.question
                wrapMode: Text.Wrap
                color: KanteStyle.textColor
            }
        }
    }
}
