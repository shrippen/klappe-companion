import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "data.js" as Data

// The settings of the work, one tab for each module and one for the project (owner, 15.12.2026:
// in one place, and each module's gear opens its own). What holds for the whole app is on the
// settings page of the menu.
//
//   ‹ Einstellungen
//   VFX-Datenblatt  LICHT  Sucher  Projekt
//                   ▔▔▔▔▔
//   [ the section of the module ]
ShellPage {
    id: page

    // The tab shown: a module's id, or PROJECT. Without one the first.
    property string section: ""
    // Where back goes when the page below is not the one that asked, as a camera page, which is
    // closed meanwhile: `{ name, props }`, for `swap`.
    property var returnTo: null
    // Then the whole window is its own, as it was the camera's: no start page beside it (Main.qml).
    readonly property bool alone: page.returnTo !== null

    readonly property string projectTab: "project"
    readonly property bool hasProject: (Data.parse(Shell.homeView())?.open ?? null) !== null
    // The modules with something to set here; without a project only those that need none.
    readonly property var modules: (page.Window.window?.modules ?? []).filter(m => m.settingsSection && (page.hasProject || !m.settingsNeedProject))
    readonly property var tabs: page.modules.map(m => ({ id: m.id, title: m.title })).concat(page.hasProject ? [{ id: page.projectTab, title: "ui.project" }] : [])
    readonly property int tab: Math.max(0, page.tabs.findIndex(t => t.id === page.section))
    readonly property var module: page.modules.find(m => m.id === page.tabs[page.tab]?.id) ?? null

    title: Texts.t("ui.settings")

    // From a camera the phone is on its side, and stays so; the camera page says it again at the
    // way back.
    Component.onCompleted: {
        if (page.returnTo) {
            Platform.setTurning(Platform.Turning.Free)
        }
    }

    function back() {
        if (page.returnTo) {
            page.swap(page.returnTo.name, page.returnTo.props)
            return
        }
        page.close()
    }

    // The system's back goes the same way as the button.
    onBackRequested: event => {
        if (page.returnTo) {
            event.accepted = true
            page.back()
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        KanteTabBar {
            objectName: "settingsTabs"
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(48)
            look: KanteTabBar.Look.Underline
            accessibleName: Texts.t("ui.settings")
            model: page.tabs.map(t => Texts.t(t.title))
            currentIndex: page.tab
            onActivated: index => page.section = page.tabs[index].id
        }

        // The module's section, by its entry in the module list. Made beside the page sliding in: made
        // with it, the page came 0.3 s after the tap (Pixel 4, NF-08).
        Loader {
            asynchronous: true
            objectName: "settingsSection"
            // Not before `owner` is set: a tap would go nowhere.
            visible: page.module !== null && status === Loader.Ready
            Layout.fillWidth: true
            source: page.module ? Qt.resolvedUrl("../" + page.module.settingsSection + ".qml") : ""
            onLoaded: item.owner = page
        }

        SectionCard {
            visible: page.module === null && page.hasProject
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
