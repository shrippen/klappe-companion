import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// The day (LF-02, LF-03): its name and date, the fields of the level Drehtag, the other days to
// switch to, a new day, delete.
VfxPage {
    id: page

    required property var start
    readonly property var day: start.day

    title: day ? day.name : ""

    // The presets of the field being typed in sit right above the keyboard (LF-46).
    footer: SuggestionBar { id: chips }

    onReload: {
        const rows = page.start.shownDay !== "" ? Data.parse(Vfx.dayFields(page.start.shownDay)) : null
        dayFields.update(rows ?? [])
    }

    FieldsModel { id: dayFields }

    AddDialog {
        id: adding

        label: Texts.t("ui.day.name")
        add: name => Vfx.addDay(name)
        onDone: id => {
            Shell.openDay(page.start.projectId, id)
            page.leave()
            page.start.change(() => {
                page.start.dayId = id
                page.start.takeId = ""
                page.start.splatId = ""
            })
            page.start.openTab(0)
        }
    }
    ConfirmDialog {
        id: removal

        question: Data.fill(Texts.t("ui.day.delete_ask"), [page.day ? page.day.name : ""])
        onAccepted: {
            const id = page.start.shownDay
            page.leave()
            page.start.change(() => {
                Vfx.remove("day", id)
                page.start.dayId = ""
            })
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(10)

        RowLayout {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(6)

            TextCell {
                Layout.fillWidth: true
                row: ({ label: Texts.t("ui.day.name"), value: page.day ? page.day.name : "" })
                onCommit: value => Vfx.editDay(page.start.shownDay, value ?? "", page.day.date)
            }
            // The date is saved when the field is left; the services read 2026-12-03 and 3.12.2026.
            TextCell {
                Layout.fillWidth: true
                live: false
                row: ({ label: Texts.t("ui.day.date"), value: page.day ? page.day.date : "" })
                onCommit: value => {
                    if (value) {
                        Vfx.editDay(page.start.shownDay, page.day.name, value)
                    }
                }
            }
        }
        FieldList {
            Layout.fillWidth: true
            fields: dayFields
            entityKind: "day"
            entityId: page.start.shownDay
            onSuggesting: (row, cell, focused) => chips.follow(row, cell, focused)
        }

        KanteSectionLabel {
            Layout.fillWidth: true
            text: Texts.t("ui.day.switch")
            rule: true
        }
        Repeater {
            model: page.start.days

            CutButton {
                id: item

                required property var modelData
                readonly property bool current: modelData.id === page.start.shownDay

                Layout.fillWidth: true
                implicitHeight: KanteStyle.unit(52)
                color: current ? KanteStyle.tint2Color : KanteStyle.cardColor
                accessibleName: modelData.name
                onClicked: {
                    Shell.openDay(page.start.projectId, modelData.id)
                    page.start.change(() => {
                        page.start.dayId = modelData.id
                        page.start.takeId = ""
                        page.start.splatId = ""
                    })
                    page.start.openTab(0)
                    page.leave()
                }

                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    x: KanteStyle.unit(14)
                    text: (item.current ? "✓ " : "") + item.modelData.name + " · " + item.modelData.date
                    color: KanteStyle.strongTextColor
                    font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
                }
            }
        }
        KanteButton {
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(52)
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Primary
            text: "+ " + Texts.t("ui.day.add")
            onClicked: adding.ask()
        }
        KanteButton {
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            destructive: true
            emphasis: KanteButton.Emphasis.Quiet
            text: Texts.t("ui.day.delete")
            onClicked: removal.open()
        }
    }
}
