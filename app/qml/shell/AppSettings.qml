import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "data.js" as Data

// The settings' section of the app: server and sync of the open project, and what holds for all
// projects: device name, language, theme, trash, backup and import (LF-61).
ColumnLayout {
    id: section

    // The settings page that shows it.
    property Item owner: null
    // The shell: it shows the saved choices (theme, language) and saves them; the session switches
    // the language.
    readonly property var app: section.owner ? section.owner.Window.window : null
    property string backupPath: ""
    property string note: ""
    // The module's entry in the window's module list (one so far): it joins days.
    readonly property var module: section.app ? section.app.modules[0] : null

    // The open project's name, empty without one.
    property string project: ""
    // The languages to choose from, each by its own name.
    property var languages: []

    spacing: KanteStyle.unit(12)

    function read() {
        const home = Data.parse(Shell.homeView())
        section.project = home?.projects.find(p => p.id === home.open)?.name ?? ""
        section.languages = Data.parse(Shell.languagesView()) ?? []
        section.deviceName = Data.parse(Shell.deviceName()) ?? ""
        section.backupContents = Data.parse(Shell.backupContents())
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
                section.note = Texts.t("ui.import.failed")
                return
            }
            importing.file = name
            importing.open()
        }
    }
    ImportDialog {
        id: importing

        objectName: "importDialog"

        // The ids of the pages open now may not exist after: back to the start page first.
        onAboutToRun: section.app.resetData()
        onDone: result => {
            section.note = section.importNote(result)
            section.joinable = result ? result.offers : []
            // The step back to the start page closed this page: the window tells.
            if (result) {
                section.app.tell(section.note)
            }
        }
    }

    Reread {
        page: section
        source: Shell
        ready: Shell.ready
        onReread: section.read()
    }

    SectionCard {
        visible: section.project !== ""
        Layout.fillWidth: true
        title: Texts.t("ui.account")

        ScopeLine {
            objectName: "syncScope"
            project: section.project
        }
        KanteButton {
            objectName: "syncPage"
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            text: Texts.t("ui.account")
            onClicked: section.owner.push("shell/AccountPage", {})
        }
    }

    ScopeLine {
        objectName: "phoneScope"
        scope: ScopeLine.Scope.Phone
    }
    SectionCard {
        Layout.fillWidth: true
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
                value: section.deviceName
                restoreMode: Binding.RestoreNone
            }
            onTextEdited: typing.typed()
            onEditingFinished: {
                typing.settle()
                Shell.setDeviceName(text)
            }
            // NF-02: saved 0.5 s after the last key, like the cells of the module.
            SaveWhileTyping {
                id: typing

                onDue: Shell.setDeviceName(nameField.text)
            }
        }
    }

    SectionCard {
        Layout.fillWidth: true
        title: Texts.t("ui.language")

        Flow {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(8)

            Repeater {
                model: section.languages

                KanteButton {
                    required property var modelData
                    readonly property bool chosen: Texts.language === modelData.value

                    size: KanteButton.Size.Large
                    text: (chosen ? "✓ " : "") + modelData.text
                    emphasis: chosen ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                    onClicked: section.app.savePrefs(section.app.prefs.theme, modelData.value)
                }
            }
        }
    }

    SectionCard {
        Layout.fillWidth: true
        title: Texts.t("ui.theme")

        Flow {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(8)

            Repeater {
                model: [{ code: "dark", key: "ui.theme.dark" }, { code: "light", key: "ui.theme.light" }]

                KanteButton {
                    required property var modelData
                    readonly property bool chosen: section.app?.prefs.theme === modelData.code

                    size: KanteButton.Size.Large
                    text: (chosen ? "✓ " : "") + Texts.t(modelData.key)
                    emphasis: chosen ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                    onClicked: section.app.savePrefs(modelData.code, section.app.prefs.language)
                }
            }
        }
    }

    SectionCard {
        Layout.fillWidth: true
        title: Texts.t("ui.trash")

        KanteButton {
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            text: Texts.t("ui.trash")
            onClicked: section.owner.push("shell/TrashPage", {})
        }
    }

    SectionCard {
        Layout.fillWidth: true
        title: Texts.t("ui.backup")

        ContentsLines {
            Layout.fillWidth: true
            contents: section.backupContents
            prefix: "backup"
        }
        KanteButton {
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            text: Texts.t("ui.backup.make")
            onClicked: {
                section.backupPath = Shell.backup()
                section.note = ""
            }
        }
        ShareActions {
            visible: section.backupPath !== ""
            path: section.backupPath
            fileName: Data.baseName(section.backupPath)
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
            visible: section.note !== ""
            Layout.fillWidth: true
            text: section.note
            color: KanteStyle.mutedTextColor
            wrapMode: Text.Wrap
        }
        // Projects and days of one name that the import made: offered here, and on their pages.
        JoinOffers {
            Layout.fillWidth: true
            offers: section.joinable
            offersOnly: true
            kind: "project"
            onJoined: section.joinable = Data.parse(Shell.joinOffers()) ?? []
        }
        JoinOffers {
            Layout.fillWidth: true
            offers: section.joinable
            offersOnly: true
            kind: "day"
            project: ""
            join: pair => section.module.joinDays(pair)
            onJoined: section.joinable = Data.parse(Shell.joinOffers()) ?? []
        }
    }
}
