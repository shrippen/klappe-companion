import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// Edits one time with its date (a take's time): the same cell as a time field, in a dialog.
KanteDialog {
    id: dialog

    property alias row: cell.row
    property alias owner: cell.owner

    signal changed(var value, string owner)

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Large
    title: cell.row.label ?? ""
    standardButtons: QQC2.Dialog.Ok
    acceptText: { Texts.language; return Texts.t("ui.done") }

    OpaqueBack { dialog: dialog }

    TimeCell {
        id: cell

        width: parent.width
        onCommit: (value, owner) => dialog.changed(value, owner)
    }
}
