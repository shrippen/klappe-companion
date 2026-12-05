import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data
import "../shell"

// The project's field template (Entwurf F2, LF-40): the fields of one level in order, each with
// its kind and a switch; a tap opens the field (G). The fourth tab is the lens list.
VfxPage {
    id: page

    // A level name of the template or "lenses".
    property string level: "take"
    property var view: null
    readonly property var tabs: ["day", "take", "new_setup", "splat", "lenses"]

    title: Texts.t("ui.template")

    onLevelChanged: page.refresh()
    onReload: {
        if (page.level === "lenses") {
            return
        }
        page.view = Data.parse(Vfx.templateView(page.level))
        rows.update(page.view ? page.view.fields : [])
    }

    FieldsModel { id: rows }

    NameDialog {
        id: adding

        label: Texts.t("ui.field.name")
        onChosen: name => {
            const id = Vfx.addField(page.level, name, "text")
            if (id !== "") {
                page.push("FieldPage", { fieldId: id })
            }
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(8)

        Flickable {
            Layout.fillWidth: true
            implicitHeight: KanteStyle.unit(52)
            contentWidth: tabRow.implicitWidth
            clip: true
            boundsBehavior: Flickable.StopAtBounds

            Row {
                id: tabRow

                spacing: KanteStyle.unit(4)

                Repeater {
                    model: page.tabs

                    CutButton {
                        id: tab

                        required property string modelData
                        readonly property bool chosen: page.level === modelData

                        implicitHeight: KanteStyle.unit(48)
                        implicitWidth: label.implicitWidth + KanteStyle.unit(28)
                        color: chosen ? KanteStyle.primaryColor : KanteStyle.cardColor
                        accessibleName: label.text
                        onClicked: page.level = modelData

                        Text {
                            id: label

                            anchors.centerIn: parent
                            text: tab.modelData === "lenses" ? Texts.t("ui.lens.list") : Texts.t("vfx.level." + tab.modelData)
                            color: tab.chosen ? KanteStyle.primaryTextColor : KanteStyle.textColor
                            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 0.95)
                        }
                    }
                }
            }
        }

        LensList {
            visible: page.level === "lenses"
            Layout.fillWidth: true
        }

        ColumnLayout {
            visible: page.level !== "lenses"
            Layout.fillWidth: true
            spacing: KanteStyle.unit(3)

            Repeater {
                model: rows.model

                CutButton {
                    id: item

                    required property string json
                    readonly property var field: JSON.parse(json)

                    Layout.fillWidth: true
                    implicitHeight: KanteStyle.unit(52)
                    color: field.enabled ? KanteStyle.cardColor : KanteStyle.sunkenColor
                    accessibleName: field.label
                    onClicked: page.push("FieldPage", { fieldId: field.id })

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: KanteStyle.unit(12)
                        anchors.rightMargin: KanteStyle.unit(8)
                        spacing: KanteStyle.unit(8)

                        Text {
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                            text: item.field.label
                            color: item.field.enabled ? KanteStyle.textColor : KanteStyle.disabledTextColor
                            font.strikeout: !item.field.enabled
                            font.pointSize: KanteStyle.defaultFont.pointSize
                        }
                        Text {
                            visible: item.field.key_clash
                            text: Texts.t("ui.template.key_clash")
                            color: KanteStyle.warningColor
                            font: KanteStyle.labelFont()
                        }
                        Text {
                            visible: item.field.required
                            text: Texts.t("ui.field.required_mark")
                            color: KanteStyle.warningColor
                            font: KanteStyle.labelFont()
                        }
                        Text {
                            visible: item.field.carry
                            text: Texts.t("ui.field.carry_mark")
                            color: KanteStyle.focusColor
                            font: KanteStyle.labelFont()
                        }
                        Text {
                            text: item.field.kind_text
                            color: KanteStyle.focusColor
                            font: KanteStyle.labelFont()
                        }
                        KanteSwitch {
                            checked: item.field.enabled
                            Accessible.name: Texts.t("ui.field.enabled")
                            onToggled: Vfx.editField(item.field.id, JSON.stringify({ enabled: checked }))
                        }
                    }
                }
            }
            KanteButton {
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(52)
                Layout.topMargin: KanteStyle.unit(6)
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Data
                text: "+ " + Texts.t("ui.field.add")
                onClicked: {
                    adding.name = ""
                    adding.open()
                }
            }
        }
    }
}
