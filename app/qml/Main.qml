import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import Companion.Platform
import "shell"
import "vfx"
import "vfx/data.js" as Data

// The shell: Kante colours (dark by default for night sets, "Leinen" light on request), the drawer
// with the list of modules, the settings and the about page, and the start-up wiring: the folders
// and the device language go from the platform to the bridge; the session decides theme and
// language from the saved choices of the person, the device language while there is none.
Kirigami.ApplicationWindow {
    id: root

    // The modules: one entry each; its start page is shown when it is chosen.
    readonly property var modules: [
        {
            title: "ui.vfx.title",
            page: "vfx/HomePage.qml",
            // The heavy pages kept by PageCache; `warm` ones are drawn once out of sight.
            preload: [
                { name: "vfx/TemplatePage", props: {}, warm: true },
                { name: "vfx/FieldPage", props: { fieldId: "" } }
            ]
        }
    ]
    // The device's choices as the session holds them (`theme`, `language`: "" for the device's);
    // saved by Vfx.setPrefs.
    property var prefs: ({})
    property bool errorSeen: false
    // What the last delete took (project, kind, key): what "Rückgängig" restores.
    property var undo: null

    // On top of the current page, so back returns to where the person came from.
    function showPage(name, props) {
        drawer.close()
        root.pages.open(root.pageStack.lastItem, name, props)
    }

    // Hands PageCache the pages every module keeps ready.
    function preloadPages() {
        const specs = []
        for (const module of root.modules) {
            specs.push(...module.preload)
        }
        root.pages.preload(specs)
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

    function loadPrefs() {
        root.prefs = JSON.parse(Vfx.prefsView() || "{}")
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
        onTriggered: root.preloadPages()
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
        value: root.prefs.theme !== "light"
    }
    Binding {
        target: KanteStyle
        property: "preferLight"
        value: root.prefs.theme === "light"
    }
    // Dialogs, toasts and menus cover the page fully: busy take pages read through them in daylight.
    Binding {
        target: KanteStyle
        property: "opaqueSurfaces"
        value: true
    }
    // Pages carry their own scopes: the window does not watch every item of a new page (NF-08).
    KanteWindowScope { window: root; shallow: true }

    // The sync at start: the password's keystore name while the read is out; empty otherwise.
    // Once per start of the app. The page's own sync answers on its own account page.
    property string startKey: ""
    property bool startSynced: false
    // The sync at start runs: only its failure is told here, the account page tells its own.
    property bool startSyncing: false

    function syncAtStart() {
        if (root.startSynced || !Vfx.ready || Vfx.syncing) {
            return
        }
        root.startSynced = true
        const key = Vfx.startSyncKey()
        if (key === "") {
            return
        }
        root.startKey = key
        Platform.readSecret(key)
    }

    Connections {
        target: Platform
        function onSecretRead(key, status, secret) {
            if (root.startKey === "" || key !== root.startKey) {
                return
            }
            root.startKey = ""
            if (status !== Platform.SecretStatus.Ok) {
                console.warn("Sync at start: no password from the keystore, status", status)
                return
            }
            // A sync started by hand while the keystore answered runs already.
            if (Vfx.syncing) {
                return
            }
            root.startSyncing = true
            Vfx.syncKlappe(secret, Platform.certificates())
        }
    }

    Connections {
        target: Vfx
        function onReadyChanged() {
            root.syncAtStart()
        }
        // A failed sync at start tells; a good one is silent, the pages read again.
        function onKlappeSynced(answer) {
            if (!root.startSyncing) {
                return
            }
            root.startSyncing = false
            const key = Data.parse(answer)?.key ?? ""
            if (key !== "") {
                root.showPassiveNotification(Texts.t(key))
            }
        }
        // Every failed command, also the same one again: the message shows once more.
        function onFailed(key) {
            root.errorSeen = false
        }
        // LF-63: a delete offers "Rückgängig" for a few seconds.
        function onRemoved(projectId, kind, key) {
            root.undo = { project: projectId, kind: kind, key: key }
            undoToast.text = Data.fill(Texts.t("ui.trash.deleted"), [Texts.t("ui.trash.kind." + kind)])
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
        actionText: Texts.t("ui.trash.undo")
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
                    text: Texts.t(modelData.title)
                    onClicked: root.showModule(modelData.page)
                }
            }
            KanteListRow {
                Layout.fillWidth: true
                density: KanteListRow.Density.Comfortable
                text: Texts.t("ui.settings")
                onClicked: root.showPage("vfx/SettingsPage", { app: root })
            }
            KanteListRow {
                Layout.fillWidth: true
                density: KanteListRow.Density.Comfortable
                text: Texts.t("ui.about")
                onClicked: root.showPage("shell/AboutPage", {})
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
            title: Texts.t(Vfx.error)
            onDismissed: root.errorSeen = true
        }
    }

    // Also when the data failed to open: the bridge then shows the default choices.
    Component.onCompleted: {
        Vfx.open(Platform.dataDir, Platform.outboxDir, Platform.language)
        root.loadPrefs()
        root.syncAtStart()
    }
}
