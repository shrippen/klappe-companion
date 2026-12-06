import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// The project's settings of the module: its name, the span and the day window of the light
// warning (LF-32), the unit of focus input, the first day's name and the buttons to the field
// template, the lenses and the filters.
VfxPage {
    id: page

    property var view: ({ project: "", scan_gap_h: 0, day_start: "", day_end: "", focus_unit: "m", first_day: "", day_presets: [] })
    // Told under the first day's name when the session refused one.
    property string dayNote: ""

    title: Texts.t("ui.project")

    onReload: page.view = Data.parse(Vfx.settingsView()) ?? page.view

    // The span and the window go to the bridge together; one that is not a time or number waits.
    function saveWindow(gap, start, end) {
        const span = gap === undefined ? page.view.scan_gap_h : gap
        const from = Data.padClock(start)
        const to = Data.padClock(end)
        if (span === null || !Data.validClock(from) || !Data.validClock(to)) {
            return
        }
        Vfx.setSettings(span, from, to, page.view.focus_unit)
    }

    // The unit of new focus input (LF-14); the other settings go along as they are.
    function saveUnit(unit) {
        Vfx.setSettings(page.view.scan_gap_h, page.view.day_start, page.view.day_end, unit)
    }

    // The name of the project's first shooting day; one the session refuses (no number at the
    // end) is told, the stored one stays.
    function saveFirstDay(name) {
        page.dayNote = Vfx.setFirstDay(name) ? "" : Texts.t("ui.project.first_day_bad")
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        SectionCard {
            title: Texts.t("ui.project")

            TextCell {
                Layout.fillWidth: true
                row: ({ label: Texts.t("ui.project.name"), value: page.view.project })
                onCommit: value => Vfx.setProject(value ?? "")
            }
            NumberCell {
                Layout.fillWidth: true
                row: ({ label: Texts.t("ui.project.span"), value: page.view.scan_gap_h, kind: { unit: Texts.t("ui.unit.hours") } })
                onCommit: value => page.saveWindow(value, page.view.day_start, page.view.day_end)
            }
            Text {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: Texts.t("ui.project.span_hint")
                color: KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(6)

                TextCell {
                    Layout.fillWidth: true
                    row: ({ label: Texts.t("ui.project.day_start"), value: page.view.day_start })
                    onCommit: value => page.saveWindow(undefined, value ?? "", page.view.day_end)
                }
                TextCell {
                    Layout.fillWidth: true
                    row: ({ label: Texts.t("ui.project.day_end"), value: page.view.day_end })
                    onCommit: value => page.saveWindow(undefined, page.view.day_start, value ?? "")
                }
            }
            ChoiceCell {
                Layout.fillWidth: true
                row: ({
                    label: Texts.t("ui.project.focus_unit"),
                    value: page.view.focus_unit,
                    kind: { options: [{ value: "m", text: Texts.t("ui.unit.m") }, { value: "ft", text: Texts.t("ui.unit.ft") }] }
                })
                // A tap on the chosen unit keeps it: a project always has one.
                onCommit: value => {
                    if (value) {
                        page.saveUnit(value)
                    }
                }
            }
            // The name of the first shooting day: a preset or one's own; later days count on.
            Text {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: Texts.t("ui.project.first_day")
                color: KanteStyle.textColor
                font: KanteStyle.labelFont()
            }
            Flow {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(8)

                Repeater {
                    model: page.view.day_presets

                    KanteButton {
                        required property string modelData
                        readonly property bool chosen: page.view.first_day === modelData

                        size: KanteButton.Size.Large
                        text: (chosen ? "✓ " : "") + modelData
                        emphasis: chosen ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                        onClicked: page.saveFirstDay(modelData)
                    }
                }
            }
            TextCell {
                Layout.fillWidth: true
                row: ({ label: Texts.t("ui.project.first_day_own"), value: page.view.first_day })
                // Saved when the field is left: a name half typed has no number at the end yet.
                live: false
                onCommit: value => page.saveFirstDay(value ?? "")
            }
            Text {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: page.dayNote !== "" ? page.dayNote : Texts.t("ui.project.first_day_hint")
                color: page.dayNote !== "" ? KanteStyle.warningColor : KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.template")
                onClicked: page.push("TemplatePage", {})
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.lens.list")
                onClicked: page.push("LensListPage", {})
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.filter.list")
                onClicked: page.push("FilterListPage", {})
            }
        }
    }
}
