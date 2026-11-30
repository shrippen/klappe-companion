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
    // What may be typed: letters and digits (a picture) or digits only (a setup); any text by default.
    property string allowed: ""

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
        inputMethodHints: dialog.allowed === "digits" ? Qt.ImhDigitsOnly
            : (dialog.allowed === "picture" ? Qt.ImhNoPredictiveText | Qt.ImhPreferUppercase : Qt.ImhNone)
        validator: RegularExpressionValidator {
            regularExpression: dialog.allowed === "digits" ? /^[0-9]*$/
                : (dialog.allowed === "picture" ? /^[A-Za-z0-9]*$/ : /^.*$/)
        }
        Accessible.name: dialog.label
        onAccepted: dialog.accept()
    }
}
