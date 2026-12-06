import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "data.js" as Data
import "../shell"

// Settings: the project (its name, the span and the day window of the light warning, LF-32), the
// field template, the account for the sync with Klappe, language, theme, backup and import (LF-61).
VfxPage {
    id: page

    // The shell: it shows the saved choices (theme, language) and saves them; the session switches
    // the language.
    required property var app
    property var view: ({ project: "", scan_gap_h: 0, day_start: "", day_end: "", focus_unit: "m", first_day: "", day_presets: [], languages: [] })
    property string backupPath: ""
    property string note: ""
    // Told under the first day's name when the session refused one.
    property string dayNote: ""

    title: Texts.t("ui.settings")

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

    // What the last import offers to join (LF-05).
    property var joinable: []

    // The note after an import: done, and which fields a key clash switched off.
    function importNote(result) {
        if (result === null) {
            return Texts.t("ui.import.failed")
        }
        const done = Texts.t("ui.import.done")
        return result.off.length === 0 ? done : done + " " + Texts.t("ui.import.off") + " " + result.off.join(", ")
    }

    FileDialog {
        id: picker

        fileMode: FileDialog.OpenFile
        nameFilters: ["JSON (*.json)"]
        onAccepted: {
            const name = Platform.copyIn(picker.selectedFile)
            if (name === "") {
                page.note = Texts.t("ui.import.failed")
                return
            }
            importing.file = name
            importing.open()
        }
    }
    ImportDialog {
        id: importing

        // The ids of the pages open now may not exist after: back to the start page first.
        onAboutToRun: page.app.resetData()
        onDone: result => {
            page.note = page.importNote(result)
            page.joinable = result ? result.offers : []
        }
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

        SectionCard {
            title: Texts.t("ui.sync")

            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.account")
                onClicked: page.push("AccountPage", {})
            }
        }

        SectionCard {
            title: Texts.t("ui.language")

            Flow {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(8)

                Repeater {
                    model: page.view.languages

                    KanteButton {
                        required property var modelData
                        readonly property bool chosen: Texts.language === modelData.value

                        size: KanteButton.Size.Large
                        text: (chosen ? "✓ " : "") + modelData.text
                        emphasis: chosen ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                        onClicked: page.app.savePrefs(page.app.prefs.theme, modelData.value)
                    }
                }
            }
        }

        SectionCard {
            title: Texts.t("ui.theme")

            Flow {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(8)

                Repeater {
                    model: [{ code: "dark", key: "ui.theme.dark" }, { code: "light", key: "ui.theme.light" }]

                    KanteButton {
                        required property var modelData
                        readonly property bool chosen: page.app.prefs.theme === modelData.code

                        size: KanteButton.Size.Large
                        text: (chosen ? "✓ " : "") + Texts.t(modelData.key)
                        emphasis: chosen ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                        onClicked: page.app.savePrefs(modelData.code, page.app.prefs.language)
                    }
                }
            }
        }

        SectionCard {
            title: Texts.t("ui.trash")

            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.trash")
                onClicked: page.push("TrashPage", {})
            }
        }

        SectionCard {
            title: Texts.t("ui.backup")

            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.backup.make")
                onClicked: {
                    page.backupPath = Shell.backup()
                    page.note = ""
                }
            }
            ShareActions {
                visible: page.backupPath !== ""
                path: page.backupPath
                fileName: Data.baseName(page.backupPath)
                mime: "application/json"
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.import")
                onClicked: picker.open()
            }
            QQC2.Label {
                visible: page.note !== ""
                Layout.fillWidth: true
                text: page.note
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
            // Projects and days of one name that the import made: offered here, and on their pages.
            JoinOffers {
                Layout.fillWidth: true
                offers: page.joinable
                offersOnly: true
                kind: "project"
                onJoined: page.joinable = Data.parse(Shell.joinOffers()) ?? []
            }
            JoinOffers {
                Layout.fillWidth: true
                offers: page.joinable
                offersOnly: true
                kind: "day"
                project: ""
                onJoined: page.joinable = Data.parse(Shell.joinOffers()) ?? []
            }
        }
    }
}
