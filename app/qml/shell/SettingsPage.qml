import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "data.js" as Data

// All settings in one place (owner, 15.12.2026): a tab for the app with the open project's sync, and
// one for each module, whose gear opens its own.
//
//   ‹ Einstellungen
//   APP  VFX  Licht  Sucher
//   ▔▔▔
//   [ the section of the tab ]
ShellPage {
    id: page

    // The tab shown: "app" or a module's id. Without one the first.
    property string section: ""
    // Where back goes when the page below is not the one that asked, as a camera page, which is
    // closed meanwhile: `{ name, props }`, for `swap`.
    property var returnTo: null
    // Then the whole window is its own, as it was the camera's: no start page beside it (Main.qml).
    readonly property bool alone: page.returnTo !== null

    // The open project's name, empty without one: the settings are its own (owner, 15.12.2026).
    property string project: ""
    readonly property bool hasProject: page.project !== ""
    onReload: {
        const home = Data.parse(Shell.homeView())
        page.project = home?.projects.find(p => p.id === home.open)?.name ?? ""
    }
    // What can be set now: `{ id, title, file }`. Without a project only what needs none.
    readonly property var tabs: [{ id: "app", title: "ui.settings.app", file: "shell/AppSettings" }]
        .concat((page.Window.window?.modules ?? []).filter(m => m.settingsSection && (page.hasProject || !m.needsProject))
                                                    .map(m => ({ id: m.id, title: m.settingsTab ?? m.title, file: m.settingsSection })))
    readonly property int tab: Math.max(0, page.tabs.findIndex(t => t.id === page.section))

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
            id: tabBar

            objectName: "settingsTabs"
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(48)
            look: KanteTabBar.Look.Underline
            accessibleName: Texts.t("ui.settings")
            model: page.tabs.map(t => Texts.t(t.title))
            currentIndex: page.tab
            onActivated: index => {
                // The section goes with its fields: one being typed in saves as it loses the focus.
                tabBar.forceActiveFocus(Qt.MouseFocusReason)
                page.section = page.tabs[index].id
            }
        }

        // Whose settings these are; the app's section says it for each of its parts.
        ScopeLine {
            objectName: "settingsScope"
            visible: page.tabs[page.tab].id !== "app"
            project: page.project
        }
        // The tab's section. Made beside the page sliding in: made with it, the page came 0.3 s after
        // the tap (Pixel 4, NF-08).
        Loader {
            asynchronous: true
            objectName: "settingsSection"
            // Not before `owner` is set: a tap would go nowhere.
            visible: status === Loader.Ready
            Layout.fillWidth: true
            source: Qt.resolvedUrl("../" + page.tabs[page.tab].file + ".qml")
            onLoaded: item.owner = page
        }
    }
}
