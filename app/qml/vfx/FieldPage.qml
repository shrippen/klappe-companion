import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data
import "../shell"

// One field of the template (Entwurf G, LF-40): its name, kind (a field of the project only),
// whether it is required for the export, carried over, shown only under a check, and the key
// in the export file, and its place among the fields of its level. Every change is saved at
// once; "Ausblenden" switches it off, its values stay (LF-43).
VfxPage {
    id: page

    required property string fieldId
    property var view: null
    readonly property bool number: view !== null && view.kind.name === "number"
    readonly property bool suggests: view !== null && (view.kind.name === "number" || view.kind.name === "text")
    readonly property bool choice: view !== null && view.kind.name === "choice"
    readonly property var kinds: view ? view.kinds : []
    readonly property var conditions: view ? view.condition_choices : []

    title: view ? view.label : ""

    onReload: page.view = page.fieldId === "" ? null : Data.parse(Vfx.fieldView(page.fieldId))

    function edit(part) {
        Vfx.editField(page.fieldId, JSON.stringify(part))
    }

    ConfirmDialog {
        id: removal

        question: Data.fill(Texts.t("ui.field.delete_ask"), [page.view ? page.view.label : ""])
        onAccepted: {
            page.leave()
            Vfx.removeField(page.fieldId)
        }
    }

    footer: BottomBar {
        KanteButton {
            Layout.preferredHeight: KanteStyle.unit(56)
            destructive: true
            text: page.view && page.view.enabled ? Texts.t("ui.field.hide") : Texts.t("ui.field.show")
            onClicked: page.edit({ enabled: !(page.view && page.view.enabled) })
        }
        KanteButton {
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(56)
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Primary
            text: Texts.t("ui.done")
            onClicked: page.leave()
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(10)
        visible: page.view !== null

        TextCell {
            Layout.fillWidth: true
            row: ({ label: Texts.t("ui.field.label"), value: page.view ? page.view.label : "" })
            onCommit: value => page.edit({ label: value ?? "" })
        }

        // The kind of a standard field is fixed; a field of the project may change it.
        ChoiceCell {
            visible: page.view !== null && page.view.user
            Layout.fillWidth: true
            row: ({ label: Texts.t("ui.field.kind"), value: page.view ? page.view.kind.name : null, kind: { options: page.kinds } })
            onCommit: value => {
                if (value !== null) {
                    page.edit({ kind: value })
                }
            }
        }
        Text {
            visible: page.view !== null && !page.view.user
            text: Texts.t("ui.field.kind") + ": " + (page.view ? page.view.kind.text : "")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
        }
        TextCell {
            visible: page.number && page.view.user
            Layout.fillWidth: true
            row: ({ label: Texts.t("ui.field.unit"), value: page.view && page.view.kind.unit ? page.view.kind.unit : "" })
            onCommit: value => page.edit({ unit: value ?? "" })
        }
        // The presets shown as chips while the field is typed in (LF-46): "100; 200; 400".
        TextCell {
            visible: page.suggests
            Layout.fillWidth: true
            row: ({ label: Texts.t("ui.field.suggestions"), value: page.view ? page.view.suggestions.map(s => s.text).join("; ") : "" })
            onCommit: value => page.edit({ suggestions: Data.toSuggestions(value ?? "") })
        }
        TextCell {
            visible: page.choice && page.view.user
            Layout.fillWidth: true
            row: ({ label: Texts.t("ui.field.choices"), value: page.view ? Data.choicesText(page.view.kind.options) : "" })
            onCommit: value => page.edit({ choices: Data.toChoices(value ?? "") })
        }

        CheckCell {
            Layout.fillWidth: true
            row: ({ label: Texts.t("ui.field.required"), value: page.view ? page.view.required : false })
            onCommit: value => page.edit({ required: value })
        }
        CheckCell {
            visible: page.view !== null && page.view.level === "take"
            Layout.fillWidth: true
            row: ({ label: Texts.t("ui.field.carry"), value: page.view ? page.view.carry : false })
            onCommit: value => page.edit({ carry: value })
        }
        ChoiceCell {
            visible: page.conditions.length > 0
            Layout.fillWidth: true
            row: ({ label: Texts.t("ui.field.condition"), value: page.view ? page.view.condition : null, kind: { options: page.conditions } })
            onCommit: value => page.edit({ condition: value })
        }
        TextCell {
            Layout.fillWidth: true
            row: ({ label: Texts.t("ui.field.export_key"), value: page.view ? page.view.export_key : "" })
            onCommit: value => page.edit({ export_key: value ?? "" })
        }

        // Position among the fields of the level; whether a move is possible comes from the view.
        RowLayout {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(10)

            KanteButton {
                Layout.fillWidth: true
                enabled: page.view !== null && !page.view.first
                text: Texts.t("ui.field.move_up")
                onClicked: Vfx.moveField(page.fieldId, "up")
            }
            KanteButton {
                Layout.fillWidth: true
                enabled: page.view !== null && !page.view.last
                text: Texts.t("ui.field.move_down")
                onClicked: Vfx.moveField(page.fieldId, "down")
            }
        }

        KanteButton {
            visible: page.view !== null && page.view.user
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            destructive: true
            emphasis: KanteButton.Emphasis.Quiet
            text: Texts.t("ui.delete")
            onClicked: removal.open()
        }
    }
}
