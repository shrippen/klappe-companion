import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// Asks for one name (a day, a lens). The dialog is made at its first `open()`, not with the
// page (NF-08).
Item {
    id: root

    // Takes no place in a layout; the dialog shows on the overlay.
    visible: false

    property string label: ""
    property string name: ""
    // What may be typed: letters and digits (a picture) or digits only (a setup); any text by default.
    property string allowed: ""
    // The dialog once it is made, else null.
    readonly property var dialog: loader.item

    // Shown below the field: another choice that goes with the name.
    property Component extra: null

    signal chosen(string name)

    function open() {
        loader.active = true
        loader.item.name = root.name
        loader.item.open()
    }

    Loader {
        id: loader

        active: false

        sourceComponent: KanteDialog {
            id: dialog

            property alias name: field.text

            parent: QQC2.Overlay.overlay
            anchors.centerIn: parent
            modal: true
            size: KanteDialog.Size.Small
            title: root.label
            standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
            acceptText: Texts.t("ui.ok")
            rejectText: Texts.t("ui.cancel")
            acceptEnabled: field.text.trim() !== ""
            onAccepted: root.chosen(field.text.trim())
            // Focus once the dialog stands (before, another item takes it back) and mark the old
            // name, so the first key replaces it.
            onOpened: {
                field.forceActiveFocus()
                field.selectAll()
            }

            ColumnLayout {
                width: parent.width
                spacing: KanteStyle.unit(12)

                KanteTextField {
                    id: field

                    objectName: "nameField"
                    Layout.fillWidth: true
                    inputMethodHints: root.allowed === "digits" ? Qt.ImhDigitsOnly
                        : (root.allowed === "picture" ? Qt.ImhNoPredictiveText | Qt.ImhPreferUppercase : Qt.ImhNone)
                    validator: RegularExpressionValidator {
                        regularExpression: root.allowed === "digits" ? /^[0-9]*$/
                            : (root.allowed === "picture" ? /^[A-Za-z0-9]*$/ : /^.*$/)
                    }
                    Accessible.name: root.label
                    onAccepted: dialog.accept()
                }
                // Why OK is locked.
                QQC2.Label {
                    objectName: "nameReason"
                    Layout.fillWidth: true
                    visible: !dialog.acceptEnabled
                    text: Texts.t("ui.field.empty")
                    wrapMode: Text.Wrap
                    color: KanteStyle.mutedTextColor
                }
                Loader {
                    Layout.fillWidth: true
                    visible: active
                    active: root.extra !== null
                    sourceComponent: root.extra
                }
            }
        }
    }
}
