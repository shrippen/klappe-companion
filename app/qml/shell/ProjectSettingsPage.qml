import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge

// The settings of the open project (opened from its page): the module's section (name, light
// warning, focus, day names, template, lenses, filters) and the sync with Klappe (account and
// folder). What holds for the whole app is on the settings page of the menu.
ShellPage {
    id: page

    // The module of the project: its entry in the window's module list (one so far).
    readonly property var module: page.Window.window ? page.Window.window.modules[0] : null

    title: Texts.t("ui.project.settings")

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        // The module's section, by its entry in the module list.
        Loader {
            Layout.fillWidth: true
            source: page.module ? Qt.resolvedUrl("../" + page.module.settingsSection + ".qml") : ""
            onLoaded: item.owner = page
        }

        SectionCard {
            title: Texts.t("ui.sync")

            KanteButton {
                objectName: "syncPage"
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.account")
                onClicked: page.push("AccountPage", {})
            }
        }
    }
}
