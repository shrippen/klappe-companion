import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// Makes a lens (QA Q2-06): the name is required; focal length and optics may stay empty and
// are what the lens page edits later. "35mm" in the name proposes the focal length until the
// person types one (QA Q4-15).
// The dialog is made at its first `open()`, not with the page (NF-08).
Item {
    id: root

    // Takes no place in a layout; the dialog shows on the overlay.
    visible: false

    // The dialog once it is made, else null.
    readonly property var dialog: loader.item

    // The id of the lens made.
    signal made(string id)

    function open() {
        loader.active = true
        loader.item.open()
    }

    Loader {
        id: loader

        active: false

        sourceComponent: KanteDialog {
            id: dialog

            readonly property string customSqueeze: "custom_squeeze"
            readonly property var opticsOptions: [
                { value: "spherical", text: Texts.t("vfx.optics.spherical") },
                { value: "anamorphic133", text: Texts.t("vfx.optics.anamorphic_133") },
                { value: "anamorphic2", text: Texts.t("vfx.optics.anamorphic_2") },
                { value: customSqueeze, text: Texts.t("vfx.optics.custom_squeeze") }
            ]
            property alias name: nameField.text
            property var optics: null
            // Why OK is locked, empty when it is not.
            readonly property string reason: {
                if (nameField.text.trim() === "") {
                    return "ui.field.empty"
                }
                if (dialog.focal === undefined) {
                    return "ui.lens.focal_bad"
                }
                return dialog.optics === dialog.customSqueeze && dialog.squeeze === undefined
                    ? "ui.lens.squeeze_bad" : ""
            }
            property bool focalTyped: false
            readonly property var focal: Data.toNumber(focalField.text)
            readonly property var squeeze: Data.toNumber(squeezeField.text)

            // What is set beyond the name; empty fields and no optics add nothing.
            function details() {
                const part = {}
                if (dialog.focal !== null) {
                    part.focal_mm = dialog.focal
                }
                if (dialog.optics !== null) {
                    part.optics = dialog.optics
                }
                if (dialog.optics === dialog.customSqueeze && dialog.squeeze !== null) {
                    part.squeeze = dialog.squeeze
                }
                return part
            }

            function proposeFocal() {
                if (dialog.focalTyped) {
                    return
                }
                const focal = Data.parse(Vfx.focalIn(nameField.text))
                focalField.text = focal === null ? "" : Texts.number(focal)
            }

            parent: QQC2.Overlay.overlay
            anchors.centerIn: parent
            modal: true
            size: KanteDialog.Size.Small
            title: Texts.t("ui.lens.name")
            standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
            acceptText: Texts.t("ui.ok")
            rejectText: Texts.t("ui.cancel")
            // A squeeze counts only while its field shows.
            acceptEnabled: nameField.text.trim() !== "" && focal !== undefined
                && (optics !== customSqueeze || squeeze !== undefined)
            onAboutToShow: {
                nameField.text = ""
                focalField.text = ""
                squeezeField.text = ""
                dialog.focalTyped = false
                dialog.optics = null
            }
            // Focus once the dialog stands (before, another item takes it back).
            onOpened: nameField.forceActiveFocus()
            // Name and details in one call: the session saves them in one step.
            onAccepted: {
                const id = Vfx.addLens(nameField.text.trim(), JSON.stringify(dialog.details()))
                if (id === "") {
                    return
                }
                root.made(id)
            }

            ColumnLayout {
                width: parent.width
                spacing: KanteStyle.unit(10)

                KanteTextField {
                    id: nameField

                    Layout.fillWidth: true
                    Accessible.name: Texts.t("ui.lens.name")
                    onTextEdited: dialog.proposeFocal()
                    // Enter takes the same check as OK.
                    onAccepted: {
                        if (dialog.acceptEnabled) {
                            dialog.accept()
                        }
                    }
                }
                QQC2.Label {
                    objectName: "lensReason"
                    Layout.fillWidth: true
                    visible: dialog.reason !== ""
                    text: Texts.t(dialog.reason)
                    wrapMode: Text.Wrap
                    color: KanteStyle.mutedTextColor
                }
                Text {
                    text: Texts.t("ui.lens.focal") + " (" + Texts.t("ui.unit.mm") + ")"
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.labelFont()
                }
                KanteTextField {
                    id: focalField

                    Layout.fillWidth: true
                    inputMethodHints: Qt.ImhFormattedNumbersOnly
                    onTextEdited: dialog.focalTyped = true
                    Accessible.name: Texts.t("ui.lens.focal")
                }
                ChoiceCell {
                    Layout.fillWidth: true
                    row: ({ label: Texts.t("ui.lens.optics"), value: dialog.optics, kind: { options: dialog.opticsOptions } })
                    onCommit: value => dialog.optics = value
                }
                Text {
                    visible: dialog.optics === dialog.customSqueeze
                    text: Texts.t("ui.lens.squeeze") + " (" + Texts.t("ui.unit.x") + ")"
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.labelFont()
                }
                KanteTextField {
                    id: squeezeField

                    visible: dialog.optics === dialog.customSqueeze
                    Layout.fillWidth: true
                    inputMethodHints: Qt.ImhFormattedNumbersOnly
                    Accessible.name: Texts.t("ui.lens.squeeze")
                }
            }
        }
    }
}
