import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// Asks for one name (a day, a lens).
KanteDialog {
    id: dialog

    property string label: ""
    property alias name: field.text

    signal chosen(string name)

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Small
    title: label
    standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
    acceptText: { Texts.language; return Texts.t("ui.ok") }
    rejectText: { Texts.language; return Texts.t("ui.cancel") }
    acceptEnabled: field.text.trim() !== ""
    onAccepted: dialog.chosen(field.text.trim())
    onAboutToShow: field.forceActiveFocus()

    OpaqueBack { dialog: dialog }

    KanteTextField {
        id: field

        width: parent.width
        Accessible.name: dialog.label
        onAccepted: dialog.accept()
    }
}
