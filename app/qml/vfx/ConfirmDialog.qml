import QtQuick
import QtQuick.Controls as QQC2
import Kante
import Companion.Bridge

// "Delete this?": a removal is asked before it happens. The title and the accept button say
// "Löschen" unless the caller names them (joining asks the same way, LF-05).
KanteDialog {
    id: dialog

    property string question: ""
    // What the dialog and its accept button are called; empty is "Löschen".
    property string heading: ""

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    destructive: true
    size: KanteDialog.Size.Small
    title: { Texts.language; return dialog.heading !== "" ? dialog.heading : Texts.t("ui.delete") }
    standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
    acceptText: { Texts.language; return dialog.heading !== "" ? dialog.heading : Texts.t("ui.delete") }
    rejectText: { Texts.language; return Texts.t("ui.cancel") }

    OpaqueBack { dialog: dialog }

    QQC2.Label {
        width: parent.width
        text: dialog.question
        wrapMode: Text.Wrap
        color: KanteStyle.textColor
    }
}
