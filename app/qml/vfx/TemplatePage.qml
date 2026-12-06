import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// The project's field template (Entwurf F2, LF-40): the fields of one level in order, each with
// its kind and a switch; a tap opens the field (G). The fourth tab is the lens list.
VfxPage {
    id: page

    // A level name of the template or "lenses".
    property string level: "take"
    property var view: null
    // The levels of the view (`levels`: value and text) and the lens list.
    readonly property var tabs: (page.view ? page.view.levels : []).concat([{ value: "lenses", text: Texts.t("ui.lens.list") }])

    title: Texts.t("ui.template")

    onLevelChanged: page.refresh()
    // The view also on the lens tab: its levels name the tabs, in the current language.
    onReload: {
        const shown = page.level === "lenses" ? "take" : page.level
        page.view = Data.parse(Vfx.templateView(shown))
        if (page.level === "lenses") {
            return
        }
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

                        required property var modelData
                        readonly property bool chosen: page.level === modelData.value

                        implicitHeight: KanteStyle.unit(48)
                        implicitWidth: label.implicitWidth + KanteStyle.unit(28)
                        color: chosen ? KanteStyle.primaryColor : KanteStyle.cardColor
                        accessibleName: label.text
                        onClicked: page.level = modelData.value

                        Text {
                            id: label

                            anchors.centerIn: parent
                            text: tab.modelData.text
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
                    implicitHeight: Math.max(KanteStyle.unit(52), facts.implicitHeight + KanteStyle.unit(16))
                    color: field.enabled ? KanteStyle.cardColor : KanteStyle.sunkenColor
                    accessibleName: field.label
                    onClicked: page.push("FieldPage", { fieldId: field.id })

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: KanteStyle.unit(12)
                        anchors.rightMargin: KanteStyle.unit(8)
                        spacing: KanteStyle.unit(8)

                        // The name above what kind of field it is: at phone width both did not
                        // fit in one row, and the name was cut to nothing.
                        ColumnLayout {
                            id: facts

                            Layout.fillWidth: true
                            spacing: KanteStyle.unit(2)

                            Text {
                                Layout.fillWidth: true
                                elide: Text.ElideRight
                                text: item.field.label
                                color: item.field.enabled ? KanteStyle.textColor : KanteStyle.disabledTextColor
                                font.strikeout: !item.field.enabled
                                font.pointSize: KanteStyle.defaultFont.pointSize
                            }
                            Text {
                                Layout.fillWidth: true
                                visible: item.field.key_clash
                                wrapMode: Text.Wrap
                                text: Texts.t("ui.template.key_clash")
                                color: KanteStyle.warningColor
                                font: KanteStyle.labelFont()
                            }
                            Text {
                                Layout.fillWidth: true
                                wrapMode: Text.Wrap
                                text: Data.kindLine(item.field, Texts.t("ui.field.required_mark"), Texts.t("ui.field.carry_mark"))
                                color: item.field.required ? KanteStyle.warningColor : KanteStyle.focusColor
                                font: KanteStyle.labelFont()
                            }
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
