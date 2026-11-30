import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import Companion.Platform
import "vfx"
import "vfx/data.js" as Data

// The shell: Kante colours (dark by default for night sets, "Leinen" light on request), the drawer
// with the list of modules, the settings and the about page, and the start-up wiring: the folders
// go from the platform to the bridge; theme and language come from the saved choices of the
// person (the bridge keeps them), the device language on the first start.
Kirigami.ApplicationWindow {
    id: root

    // The modules: one entry each; its start page is shown when it is chosen.
    readonly property var modules: [
        { title: "ui.vfx.title", page: "vfx/HomePage.qml" }
    ]
    // The device's choices; the bridge saves them (Vfx.setPrefs).
    property string theme: "dark"
    // "" until the person chose: then the device's language is used.
    property string language: ""
    property bool errorSeen: false
    // What the last delete took (project, kind, key): what "Rückgängig" restores.
    property var undo: null

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    function showPage(name, props) {
        drawer.close()
        root.pageStack.pop(root.pageStack.get(0))
        root.pages.open(root.pageStack.get(0), name, props)
    }

    function showModule(file) {
        drawer.close()
        root.pageStack.pop(root.pageStack.get(0))
    }

    // A backup is about to replace the data: the pages above the start page may show what is
    // gone, so back to the start page.
    function resetData() {
        undoToast.hide()
        root.pageStack.pop(root.pageStack.get(0))
    }

    // The language in use: the person's, else the device's if the app has it (else German).
    function applyLanguage() {
        const device = Platform.language === "en" ? "en" : "de"
        Texts.language = root.language !== "" ? root.language : device
    }

    function loadPrefs() {
        const prefs = JSON.parse(Vfx.prefsView() || "{}")
        root.theme = prefs.theme ?? "dark"
        root.language = prefs.language ?? ""
        root.applyLanguage()
    }

    function savePrefs(theme, language) {
        if (Vfx.setPrefs(theme, language)) {
            root.loadPrefs()
        }
    }

    // The first module's start page (the projects), made in place (a page pushed by url is made
    // without a parent).
    pageStack.initialPage: HomePage { id: homePage }
    pageStack.onPageRemoved: page => root.pages.release(page)
    // The heavy pages, made once in the idle time after the start (NF-08).
    readonly property PageCache pages: PageCache { pool: pool }
    Item {
        id: pool

        // Out of sight beside the window; visible only while PageCache warms the pages.
        x: -width
        width: root.width
        height: root.height
        visible: false
    }
    Timer {
        interval: 500
        running: Vfx.ready
        onTriggered: root.pages.preload()
    }
    // The start pages have no bar (their head is their own); the pages above them have theirs.
    pageStack.globalToolBar.style: pageStack.depth > 1 ? Kirigami.ApplicationHeaderStyle.Titles : Kirigami.ApplicationHeaderStyle.None

    title: "Klappe Companion"
    width: KanteStyle.unit(420)
    height: KanteStyle.unit(800)

    Binding {
        target: KanteStyle
        property: "kind"
        value: KanteStyle.Kind.Kante
    }
    Binding {
        target: KanteStyle
        property: "preferDark"
        value: root.theme !== "light"
    }
    Binding {
        target: KanteStyle
        property: "preferLight"
        value: root.theme === "light"
    }
    // Dialogs, toasts and menus cover the page fully: busy take pages read through them in daylight.
    Binding {
        target: KanteStyle
        property: "opaqueSurfaces"
        value: true
    }
    // Pages carry their own scopes: the window does not watch every item of a new page (NF-08).
    KanteWindowScope { window: root; shallow: true }

    Connections {
        target: Vfx
        // Every failed command, also the same one again: the message shows once more.
        function onFailed(key) {
            root.errorSeen = false
        }
        // LF-63: a delete offers "Rückgängig" for a few seconds.
        function onRemoved(projectId, kind, key) {
            root.undo = { project: projectId, kind: kind, key: key }
            undoToast.text = Data.fill(root.tr("ui.trash.deleted"), [root.tr("ui.trash.kind." + kind)])
            undoToast.show()
        }
        // The English detail is for the log only.
        function onDetailChanged() {
            console.warn("Vfx:", Vfx.detail)
        }
    }

    KanteToast {
        id: undoToast

        parent: root.overlay
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: KanteStyle.unit(16)
        width: Math.min(implicitWidth, parent.width - 2 * KanteStyle.unit(16))
        // On set the hands are often busy (slate, camera): 6 s ran out before the tap.
        life: 10000
        actionText: root.tr("ui.trash.undo")
        onActionTriggered: Vfx.restore(root.undo.project, root.undo.kind, root.undo.key)
    }

    // Android's Back closes the window when nothing took the key; with the drawer open it only
    // closes the drawer (one press used to leave the app).
    onClosing: close => {
        if (!drawer.drawerOpen) {
            return
        }
        close.accepted = false
        drawer.close()
    }

    globalDrawer: Kirigami.GlobalDrawer {
        id: drawer

        modal: true
        title: "Klappe Companion"

        KanteScope {
            target: drawer.contentItem
            popup: drawer
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Repeater {
                model: root.modules

                KanteListRow {
                    required property var modelData

                    Layout.fillWidth: true
                    density: KanteListRow.Density.Comfortable
                    text: root.tr(modelData.title)
                    onClicked: root.showModule(modelData.page)
                }
            }
            KanteListRow {
                Layout.fillWidth: true
                density: KanteListRow.Density.Comfortable
                text: root.tr("ui.settings")
                onClicked: root.showPage("SettingsPage", { app: root })
            }
            KanteListRow {
                Layout.fillWidth: true
                density: KanteListRow.Density.Comfortable
                text: root.tr("ui.about")
                onClicked: root.showPage("AboutPage", {})
            }
        }
    }

    // A failed command: the catalogue text of its kind; the English detail goes to the log.
    footer: Item {
        visible: Vfx.error !== "" && !root.errorSeen
        implicitHeight: visible ? failure.implicitHeight : 0

        KanteCallout {
            id: failure

            width: parent.width
            kind: KanteCallout.Kind.Danger
            autoHide: false
            dismissible: true
            title: root.tr(Vfx.error)
            onDismissed: root.errorSeen = true
        }
    }

    Component.onCompleted: {
        Texts.language = Platform.language === "en" ? "en" : "de"
        if (Vfx.open(Platform.dataDir, Platform.outboxDir)) {
            root.loadPrefs()
        }
    }
}
