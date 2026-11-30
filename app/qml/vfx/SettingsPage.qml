import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "data.js" as Data

// Settings: the project (its name, the span and the day window of the light warning, LF-32), the
// field template, language, theme, backup and import (LF-61).
VfxPage {
    id: page

    // The shell keeps the device's choices (theme, language) and applies them.
    required property var app
    property var view: ({ project: "", scan_gap_h: 0, day_start: "", day_end: "" })
    property string backupPath: ""
    property string note: ""

    title: tr("ui.settings")

    onReload: page.view = Data.parse(Vfx.settingsView()) ?? page.view

    // The span and the window go to the bridge together; one that is not a time or number waits.
    function saveWindow(gap, start, end) {
        const span = gap === undefined ? page.view.scan_gap_h : gap
        const from = Data.padClock(start)
        const to = Data.padClock(end)
        if (span === null || !Data.validClock(from) || !Data.validClock(to)) {
            return
        }
        Vfx.setSettings(span, from, to)
    }

    // What the last import offers to join (LF-05).
    property var joinable: []

    // The note after an import: done, and which fields a key clash switched off.
    function importNote(result) {
        if (result === null) {
            return tr("ui.import.failed")
        }
        const done = tr("ui.import.done")
        return result.off.length === 0 ? done : done + " " + tr("ui.import.off") + " " + result.off.join(", ")
    }

    FileDialog {
        id: picker

        fileMode: FileDialog.OpenFile
        nameFilters: ["JSON (*.json)"]
        onAccepted: {
            const name = Platform.copyIn(picker.selectedFile)
            if (name === "") {
                page.note = page.tr("ui.import.failed")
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
            title: page.tr("ui.project")

            TextCell {
                Layout.fillWidth: true
                row: ({ label: page.tr("ui.project.name"), value: page.view.project })
                onCommit: value => Vfx.setProject(value ?? "")
            }
            NumberCell {
                Layout.fillWidth: true
                row: ({ label: page.tr("ui.project.span"), value: page.view.scan_gap_h, kind: { unit: page.tr("ui.unit.hours") } })
                onCommit: value => page.saveWindow(value, page.view.day_start, page.view.day_end)
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(6)

                TextCell {
                    Layout.fillWidth: true
                    row: ({ label: page.tr("ui.project.day_start"), value: page.view.day_start })
                    onCommit: value => page.saveWindow(undefined, value ?? "", page.view.day_end)
                }
                TextCell {
                    Layout.fillWidth: true
                    row: ({ label: page.tr("ui.project.day_end"), value: page.view.day_end })
                    onCommit: value => page.saveWindow(undefined, page.view.day_start, value ?? "")
                }
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: page.tr("ui.template")
                onClicked: page.push("TemplatePage", {})
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: page.tr("ui.lens.list")
                onClicked: page.push("LensListPage", {})
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: page.tr("ui.filter.list")
                onClicked: page.push("FilterListPage", {})
            }
        }

        SectionCard {
            title: page.tr("ui.language")

            Flow {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(8)

                Repeater {
                    model: ["de", "en"]

                    KanteButton {
                        required property string modelData
                        readonly property bool chosen: Texts.language === modelData

                        size: KanteButton.Size.Large
                        text: (chosen ? "✓ " : "") + page.tr("ui.language." + modelData)
                        emphasis: chosen ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                        onClicked: page.app.savePrefs(page.app.theme, modelData)
                    }
                }
            }
        }

        SectionCard {
            title: page.tr("ui.theme")

            Flow {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(8)

                Repeater {
                    model: [{ code: "dark", key: "ui.theme.dark" }, { code: "light", key: "ui.theme.light" }]

                    KanteButton {
                        required property var modelData
                        readonly property bool chosen: page.app.theme === modelData.code

                        size: KanteButton.Size.Large
                        text: (chosen ? "✓ " : "") + page.tr(modelData.key)
                        emphasis: chosen ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                        onClicked: page.app.savePrefs(modelData.code, page.app.language)
                    }
                }
            }
        }

        SectionCard {
            title: page.tr("ui.trash")

            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: page.tr("ui.trash")
                onClicked: page.push("TrashPage", {})
            }
        }

        SectionCard {
            title: page.tr("ui.backup")

            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: page.tr("ui.backup.make")
                onClicked: {
                    page.backupPath = Vfx.backup()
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
                text: page.tr("ui.import")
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
                onJoined: page.joinable = Data.parse(Vfx.joinOffers()) ?? []
            }
            JoinOffers {
                Layout.fillWidth: true
                offers: page.joinable
                offersOnly: true
                kind: "day"
                project: ""
                onJoined: page.joinable = Data.parse(Vfx.joinOffers()) ?? []
            }
        }
    }
}
