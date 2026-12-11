import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "data.js" as Data

// Settings of the app, what holds for all projects: device name, language, theme, trash, backup
// and import (LF-61). The settings of a project, its sync with Klappe included, are on its own
// page (`ProjectSettingsPage`).
ShellPage {
    id: page

    // The shell: it shows the saved choices (theme, language) and saves them; the session switches
    // the language.
    required property var app
    property string backupPath: ""
    property string note: ""
    // The module's entry in the window's module list (one so far): it joins days.
    readonly property var module: page.Window.window ? page.Window.window.modules[0] : null

    // The languages to choose from, each by its own name.
    property var languages: []

    title: Texts.t("ui.settings")

    onReload: {
        page.languages = Data.parse(Shell.languagesView()) ?? []
        page.deviceName = Data.parse(Shell.deviceName()) ?? ""
        page.backupContents = Data.parse(Shell.backupContents())
    }

    // What a backup holds and lacks, as the session words it (Q4-08).
    property var backupContents: null

    // The name of this device (LF-78): the sync takes it to the others.
    property string deviceName: ""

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
            title: Texts.t("ui.device.name")

            QQC2.Label {
                Layout.fillWidth: true
                text: Texts.t("ui.device.hint")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
            KanteTextField {
                id: nameField

                objectName: "deviceName"

                Layout.fillWidth: true
                placeholderText: Texts.t("ui.device.example")
                inputMethodHints: Qt.ImhNoPredictiveText
                // The saved name, until the person types: a reread must not undo typed text.
                Binding on text {
                    when: !nameField.activeFocus
                    value: page.deviceName
                    restoreMode: Binding.RestoreNone
                }
                onTextEdited: nameTimer.restart()
                onEditingFinished: {
                    nameTimer.stop()
                    Shell.setDeviceName(text)
                }
                // NF-02: saved 0.5 s after the last key, like the cells of the module.
                Timer {
                    id: nameTimer

                    interval: Data.SAVE_DELAY_MS
                    onTriggered: Shell.setDeviceName(nameField.text)
                }
            }
        }

        SectionCard {
            title: Texts.t("ui.language")

            Flow {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(8)

                Repeater {
                    model: page.languages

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

            ContentsLines {
                Layout.fillWidth: true
                contents: page.backupContents
                prefix: "backup"
            }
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
            // Said before the file is chosen: the choice itself comes after it (ImportDialog).
            QQC2.Label {
                objectName: "importHint"
                Layout.fillWidth: true
                text: Texts.t("ui.import.hint")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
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
                join: pair => page.module.joinDays(pair)
                onJoined: page.joinable = Data.parse(Shell.joinOffers()) ?? []
            }
        }
    }
}
