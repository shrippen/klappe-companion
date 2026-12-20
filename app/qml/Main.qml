import QtQuick
import QtQml
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import Companion.Platform
import "shell"
import "shell/data.js" as Data
import "vfx/media.js" as Media

// The shell: Kante colours (dark by default for night sets, "Leinen" light on request), the drawer
// with the list of modules, the settings and the about page, and the start-up wiring: the folders
// and the device language go from the platform to the bridge; the session decides theme and
// language from the saved choices of the person, the device language while there is none.
Kirigami.ApplicationWindow {
    id: root

    // The modules: one entry each, the one place that names a module. `id` marks what the
    // module reports; `object` is its bridge object (`changed`, `failed`, `error`, `detail`,
    // `removed`); `projectPage` and `dayPage` open a project and a day (pages under app/qml),
    // `actions` the buttons of the start page's thumb bar, `settingsSection` the module's section of the settings (a
    // card), `keeper` a non-visual component
    // made once, `joinDays` joins two days. A module that needs no project has a `homePage` in
    // place of these: its tile on the start page and its row in the menu open it. `needsProject`:
    // nothing to do in it without one. `actions` is the thumb bar while the module is the one used
    // last: `{ text, wish }` opens the day used last, `{ text, page, props, offered }` a page, with
    // what `props()` gives, shown while `offered()`.
    readonly property var modules: [
        {
            id: "vfx",
            title: "ui.vfx.title",
            object: Vfx,
            projectPage: "vfx/ProjectPage",
            dayPage: "vfx/StartPage",
            settingsSection: "vfx/ProjectSettings",
            settingsTab: "ui.settings.vfx",
            needsProject: true,
            // The thumb bar of the start page: each opens the day used last, `wish` is what its
            // page does then ("": nothing more). No voice note without a microphone.
            actions: {
                start: { text: "ui.media.photo", wish: Media.PHOTO },
                main: { text: "ui.home.take", wish: "" },
                end: Capture.canCapture ? { text: "ui.home.note", wish: Media.VOICE } : null
            },
            // A component made once, that keeps what the device's camera and microphone bring.
            keeper: "vfx/MediaKeeper.qml",
            joinDays: pair => Vfx.joinDays(pair.project, pair.first, pair.second) ? Texts.t("ui.join.done") : Texts.t("ui.join.failed"),
            // The heavy pages kept by PageCache; `warm` ones are drawn once out of sight.
            preload: [
                { name: "vfx/StartPage", props: { projectId: "", dayId: "", opened: false }, warm: true },
                { name: "vfx/ProjectPage", props: { projectId: "", opened: false }, warm: true },
                { name: "vfx/TemplatePage", props: {}, warm: true },
                { name: "vfx/FieldPage", props: { fieldId: "" } },
                // Not for its speed: its preview must not go (see there).
                { name: "vfx/CameraPage", props: { opened: false } }
            ]
        },
        {
            id: "light",
            title: "ui.light.title",
            object: Light,
            homePage: "licht/MeasurePage",
            actions: {
                start: { text: "ui.light.mode.monitor", page: "licht/MeasurePage", props: () => ({ wish: "monitor" }) },
                main: { text: "ui.light.mode.greenscreen", page: "licht/MeasurePage", props: () => ({ wish: "greenscreen" }) },
                end: { text: "ui.home.pictures", page: "licht/ListPage", props: () => ({ direct: true }) }
            },
            settingsSection: "licht/LightSettings",
            preload: [
                { name: "licht/MeasurePage", props: { opened: false } },
                { name: "licht/ListPage", props: { opened: false }, warm: true },
                { name: "licht/MeasurementPage", props: { measurementId: "", opened: false }, warm: true },
                { name: "licht/PicturePage", props: { pictureId: "", opened: false }, warm: true }
            ]
        },
        {
            id: "sucher",
            title: "ui.sucher.title",
            object: Sucher,
            homePage: "sucher/FinderPage",
            // A shooting day names no location, so the last one stands in for it.
            actions: {
                start: { text: "ui.home.pictures", page: "sucher/ListPage", props: () => ({ direct: true }) },
                main: { text: "ui.sucher.open", page: "sucher/FinderPage" },
                end: {
                    text: "ui.home.last_place",
                    page: "sucher/FinderPage",
                    props: () => {
                        const last = Data.parse(Sucher.lastPlace())
                        return { place: last?.id ?? "", placeName: last?.name ?? "" }
                    },
                    offered: () => Data.parse(Sucher.lastPlace()) !== null
                }
            },
            settingsSection: "sucher/FinderSettings",
            needsProject: true,
            preload: [
                { name: "sucher/ListPage", props: { opened: false }, warm: true },
                { name: "sucher/PlacePage", props: { place: "", placeName: "", opened: false }, warm: true },
                { name: "sucher/StillPage", props: { stillId: "", opened: false }, warm: true },
                { name: "sucher/FinderPage", props: { opened: false } }
            ]
        }
    ]
    // The device's choices as the session holds them (`theme`, `language`: "" for the device's);
    // saved by Shell.setPrefs.
    property var prefs: ({})
    property bool errorSeen: false
    // The key of the last failure of either object, empty when it was cleared.
    property string failKey: ""
    // The object that set it ("shell" or a module's id); only it clears the bar.
    property string failFrom: ""

    // What each object's `error` holds now (by "shell" or a module's id), for the bar to fall back on.
    property var errors: ({})

    // A command failed, also the same one again: the bar shows its message once more.
    function raise(from, key) {
        root.errors[from] = key
        root.failKey = key
        root.failFrom = from
        root.errorSeen = false
    }

    // The `error` of an object changed: a failure takes the bar; a success clears it only when
    // that object's failure is what it shows, and then another object's failure still held shows.
    function failed(from, key) {
        root.errors[from] = key
        if (key !== "") {
            root.failKey = key
            root.failFrom = from
            return
        }
        if (root.failFrom !== from) {
            return
        }
        root.failKey = ""
        root.failFrom = ""
        for (const other in root.errors) {
            if (root.errors[other] === "") {
                continue
            }
            root.failKey = root.errors[other]
            root.failFrom = other
            return
        }
    }
    // What the last delete took (project, kind, key): what "Rückgängig" restores.
    property var undo: null

    // LF-63: a delete (of a module or a project) offers "Rückgängig" for a few seconds.
    function offerUndo(projectId, kind, key, kindText) {
        root.undo = { project: projectId, kind: kind, key: key }
        undoToast.text = Data.fill(Texts.t("ui.trash.deleted"), [kindText])
        undoToast.tell()
    }

    // A short message of what happened, over every page.
    function tell(text) {
        doneToast.text = text
        doneToast.tell()
    }

    // On top of the current page, so back returns to where the person came from.
    function showPage(name, props) {
        drawer.close()
        root.pages.open(name, props)
    }

    // Opens a project's page (the first module's, as the project list does): the session switches
    // to the project, then the page. Measured from the tap (NF-08); a refusal leaves nothing.
    function openProject(projectId) {
        const page = root.modules[0].projectPage
        const what = "push:" + page
        root.timing.begin(what)
        const opened = Shell.openProject(projectId)
        root.timing.lap(what, "bridge")
        if (opened) {
            root.pages.open(page, { projectId: projectId })
            root.noteModule(root.modules[0])
            return
        }
        root.timing.cancel(what)
    }

    // The same for a day of a project, on the take screen. `wish`: what the page does then (an
    // action of the module), "" for nothing more.
    function openDay(projectId, dayId, wish) {
        const page = root.modules[0].dayPage
        const what = "push:" + page
        root.timing.begin(what)
        const opened = Shell.openDay(projectId, dayId)
        root.timing.lap(what, "bridge")
        if (opened) {
            root.pages.open(page, { dayId: dayId, projectId: projectId, wish: wish ?? "" })
            root.noteModule(root.modules[0])
            return
        }
        root.timing.cancel(what)
    }

    // The id of the module the pages belong to: the one with a page of its own open, else the
    // first, as the project list is its start page.
    function openModule() {
        const open = root.modules.find(m => m.homePage && m.preload.some(spec => root.pages.inUse[spec.name]))
        return (open ?? root.modules[0]).id
    }

    // A module's own first page; the others share the project list as their start page, which shows
    // the project in the module that opens it.
    function showModule(entry) {
        drawer.close()
        root.toStart()
        root.noteModule(entry)
        if (entry.homePage) {
            root.pages.open(entry.homePage, {})
        }
    }

    // A page of a module, from an action of the thumb bar.
    function runAction(entry, action) {
        strayTaps.restart()
        root.pages.open(action.page, action.props?.() ?? {})
        root.noteModule(entry)
    }

    // Where the thumb bar was, the page it opened has its own buttons: the second tap of a double tap
    // is not for them.
    Timer {
        id: strayTaps

        interval: 500
    }
    MouseArea {
        z: 1
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: homePage.footer.height
        visible: strayTaps.running
    }

    // The module used last: the start page shows its actions.
    property string lastModule: ""

    function noteModule(entry) {
        if (root.lastModule !== entry.id) {
            root.lastModule = entry.id
            Shell.noteModule(entry.id)
        }
    }

    // Back to the start page, whatever is open above it.
    function toStart() {
        root.pageLayer.close()
        root.pageStack.pop(root.pageStack.get(0))
    }

    // A backup is about to replace the data: the pages above the start page may show what is
    // gone, so back to the start page.
    function resetData() {
        undoToast.hide()
        root.toStart()
    }

    function loadPrefs() {
        root.prefs = JSON.parse(Shell.prefsView() || "{}")
        root.lastModule = root.prefs.module ?? ""
    }

    function savePrefs(theme, language) {
        if (Shell.setPrefs(theme, language)) {
            root.loadPrefs()
        }
    }

    // The projects, made in place (a page pushed by url is made without a parent).
    pageStack.initialPage: ProjectsPage { id: homePage }
    pageStack.onPageRemoved: page => {
        // Android's Kirigami leaves a closed page where it was and drawn: the meter, closed on its
        // side, lay over the list below.
        if (page.alone ?? false) {
            page.visible = false
            // Only such a page turns with the phone, however it was left (the next one says it anew).
            Platform.setTurning(Platform.Turning.Upright)
        }
        root.pages.release(page)
    }
    // The system's back only steps to the page before: the one it closed stays on the stack, out of
    // sight, and a note went on recording there. It goes as with "‹". In a wide window
    // (desktop, tablet) pages stand side by side: as many stay, the current one included, as the
    // window has columns for, until it gets narrow.
    pageStack.onCurrentIndexChanged: Qt.callLater(root.dropClosed)
    // A page that says `alone` (the light meter) takes the whole window, also where pages stand
    // side by side.
    Binding {
        target: root.pageStack.columnView
        property: "columnResizeMode"
        value: Kirigami.ColumnView.SingleColumn
        when: root.pageStack.currentItem?.alone ?? false
    }
    pageStack.onWidthChanged: Qt.callLater(root.dropClosed)
    // The pages below one that has the window alone are out of sight, so they are hidden once it
    // has slid in: turning the phone laid them out anew, 1.4 s on the Pixel 4 in place of 0.3 s.
    // Shown again the moment it goes.
    pageStack.onCurrentItemChanged: {
        const page = root.pageStack.currentItem
        if (!(page?.alone ?? false)) {
            root.showBelow(Main.Below.Shown)
            return
        }
        page.visible = true
        cover.restart()
    }
    Timer {
        id: cover

        interval: 600
        onTriggered: root.showBelow(root.pageStack.currentItem?.alone ? Main.Below.Hidden : Main.Below.Shown)
    }
    enum Below { Shown, Hidden }

    function showBelow(below) {
        const stack = root.pageStack
        for (let i = 0; i < stack.depth; ++i) {
            stack.get(i).visible = below === Main.Below.Shown || i >= stack.currentIndex
        }
        // Kirigami's column closes up over hidden pages only with its next layout: asked for now, not
        // left to the first turn.
        stack.columnView.bottomPadding = 1
        stack.columnView.bottomPadding = 0
    }

    function dropClosed() {
        const stack = root.pageStack
        // A page that had the window alone does not stay beside the one it was left for.
        for (let i = stack.currentIndex + 1; i < stack.depth; ++i) {
            if (stack.get(i).alone ?? false) {
                stack.pop(stack.get(i - 1))
                return
            }
        }

        // Nor does one stay beside a page that has it alone now: "‹" would close that one instead.
        const alone = stack.currentItem?.alone ?? false
        const columns = alone ? 1 : Math.max(1, Math.floor(stack.width / stack.defaultColumnWidth))
        const inSight = stack.currentIndex + columns
        if (inSight < stack.depth) {
            stack.pop(stack.get(inSight - 1))
        }
    }
    // A page over the whole stack (the camera).
    readonly property PageLayer pageLayer: PageLayer {
        parent: root.pageStack
        width: root.pageStack.width
        height: root.pageStack.height
        onLeft: page => root.pages.release(page)
    }
    // The heavy pages, made once in the idle time after the start (NF-08).
    readonly property PageCache pages: PageCache {
        pool: pool
        timing: root.timing
        stack: root.pageStack
        layer: root.pageLayer
        // The pages every module keeps ready.
        specs: {
            const specs = []
            for (const module of root.modules) {
                specs.push(...module.preload)
            }
            return specs
        }
    }
    // NF-08: what a tap costs, in the log (Timing.qml); the start from main.cpp's first line.
    property real startEpochMs: Date.now()
    readonly property Timing timing: Timing { window: root }
    Item {
        id: pool

        // Out of sight beside the window; visible only while PageCache warms the pages.
        x: -width
        width: root.width
        height: root.height
        visible: false
    }
    // 100 ms, not 500: a tap before the pages are kept makes them at the tap (PageCache.hurry),
    // which costs 0.4 s on the Pixel 4. The incubation runs in the idle time, so it hardly
    // delays the first frames.
    Timer {
        interval: 100
        running: Shell.ready
        onTriggered: root.pages.preload()
    }
    // The start pages have no bar (their head is their own); the pages above them have theirs.
    pageStack.globalToolBar.style: pageStack.depth > 1 ? Kirigami.ApplicationHeaderStyle.Titles : Kirigami.ApplicationHeaderStyle.None

    title: "Klappe Companion"
    // Seen for a moment as a page goes by the system's back.
    color: KanteStyle.backgroundColor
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
    // The system's signs in the status bar follow the app's ground, not the system's mode: they
    // were dark on dark while the phone was in light mode.
    readonly property int systemScheme: root.prefs.theme === "light" ? Qt.ColorScheme.Light : Qt.ColorScheme.Dark
    Binding {
        target: Application.styleHints
        property: "colorScheme"
        value: root.systemScheme
    }
    // Dialogs, toasts and menus cover the page fully: busy take pages read through them in daylight.
    Binding {
        target: KanteStyle
        property: "opaqueSurfaces"
        value: true
    }
    // Pages carry their own scopes: the window does not watch every item of a new page (NF-08).
    KanteWindowScope { window: root; shallow: true }

    // The sync of the shell: the password's keystore name while the read is out; empty otherwise.
    // The one at start runs once per start of the app. The page's own sync answers on its own
    // account page.
    property string startKey: ""
    property bool startSynced: false
    // The sync of the shell runs: only its failure is told here, the account page tells its own.
    property bool startSyncing: false

    // The keystore gave no password: no sync starts. `key` is the message's; the page that asked
    // (the day close) tells it too.
    signal syncRefused(string key)

    // The one place the password is fetched for the sync of the shell.
    Secret {
        id: startSecret

        onGot: (secret, key) => {
            root.startKey = ""
            // The project changed while the keystore answered: this password is not its own; the
            // project open now syncs with its own, so a page waiting for the sync goes on.
            if (Shell.startSyncKey() !== key) {
                root.syncNow()
                return
            }
            // The password is there now: what told its absence goes; the shell's own error, if any, returns.
            if (root.errors.shell === "ui.account.no_password" || root.errors.shell === "ui.account.keystore") {
                root.failed("shell", Shell.error)
            }
            // A sync started by hand while the keystore answered runs already.
            if (Shell.syncing) {
                return
            }
            root.startSyncing = true
            Shell.syncKlappe(secret, Platform.certificates())
        }
        // Missing: the person enters it on the account page; else the keystore is the trouble.
        onFailed: (message, key) => {
            console.warn("Sync at start: no password from the keystore:", message)
            root.startKey = ""
            // The project changed while the keystore answered: the failure is not the open
            // project's; it syncs with its own password.
            if (Shell.startSyncKey() !== key) {
                root.syncNow()
                return
            }
            root.raise("shell", message)
            root.syncRefused(message)
        }
    }

    // The door of the pages to the sync: syncs now with the password from the keystore; a refusal
    // comes as `syncRefused`.
    function requestSync() {
        root.syncNow()
    }

    // Syncs with the password from the keystore: at start, by a tap on the status (LF-75) and
    // when the network returns. The read is one at a time; a running sync is not doubled.
    function syncNow() {
        if (!Shell.ready || Shell.syncing || root.startKey !== "") {
            return
        }
        const key = Shell.startSyncKey()
        if (key === "") {
            return
        }
        root.startKey = key
        startSecret.fetch(key)
    }

    function syncAtStart() {
        if (root.startSynced || !Shell.ready || Shell.syncing) {
            return
        }
        root.startSynced = true
        root.syncNow()
    }

    // The network is back: what waited for it goes up (LF-75).
    function syncIfWaiting() {
        const status = Data.parse(Shell.syncStatus())
        if (status?.linked && status.waiting) {
            root.syncNow()
        }
    }

    Connections {
        target: Platform
        // Of a project that left the phone (LF-63): a failure is tried again at the next start.
        function onSecretDeleted(key, status) {
            if (status !== Platform.SecretStatus.Failed && JSON.parse(Shell.goneSecrets()).includes(key)) {
                Shell.secretGone(key)
            }
        }
        function onOnlineChanged() {
            if (Platform.online) {
                root.syncIfWaiting()
            }
        }
    }

    Connections {
        target: Shell
        function onReadyChanged() {
            if (Shell.ready) {
                root.syncAtStart()
            }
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
            root.raise("shell", key)
        }
        function onErrorChanged() {
            root.failed("shell", Shell.error)
        }
        function onRemoved(projectId, kind, key, kindText) {
            root.offerUndo(projectId, kind, key, kindText)
        }
        // The English detail is for the log only.
        function onDetailChanged() {
            console.warn("Shell:", Shell.detail)
        }
    }

    // Each module's keeper, made once and kept for the whole run.
    Instantiator {
        model: root.modules

        delegate: Loader {
            id: keeper

            required property var modelData

            asynchronous: false
            source: modelData.keeper ? Qt.resolvedUrl(modelData.keeper) : ""

            // Its `error` is its own: the module's object clears only what that object failed at.
            Connections {
                target: keeper.item

                function onErrorChanged() {
                    const from = keeper.modelData.id + "-keeper"
                    if (keeper.item.error !== "") {
                        root.raise(from, keeper.item.error)
                        return
                    }
                    root.failed(from, "")
                }
            }
        }
    }

    // Each module's reports: a change of its data counts the one `revision`, the shell's.
    Instantiator {
        model: root.modules

        delegate: Connections {
            id: report

            required property var modelData

            target: report.modelData.object
            function onChanged() {
                Shell.bump()
            }
            function onFailed(key) {
                root.raise(report.modelData.id, key)
            }
            function onErrorChanged() {
                root.failed(report.modelData.id, report.modelData.object.error)
            }
            function onRemoved(projectId, kind, key, kindText) {
                root.offerUndo(projectId, kind, key, kindText)
            }
            // The English detail is for the log only.
            function onDetailChanged() {
                console.warn(report.modelData.id + ":", report.modelData.object.detail)
            }
        }
    }

    PageToast {
        id: undoToast
        objectName: "undoToast"

        parent: root.overlay
        above: root.pageStack.currentItem?.lowButtons ?? root.pageStack.currentItem?.footer ?? null
        actionText: Texts.t("ui.trash.undo")
        onActionTriggered: Shell.restore(root.undo.project, root.undo.kind, root.undo.key)
    }
    PageToast {
        id: doneToast
        objectName: "doneToast"

        parent: root.overlay
        above: root.pageStack.currentItem?.lowButtons ?? root.pageStack.currentItem?.footer ?? null
    }
    // Whoever opens the next page has gone on, and a camera has its buttons where the message is;
    // the entry is still in the trash.
    Connections {
        target: root.pageStack
        function onPagePushed() {
            undoToast.hide()
            doneToast.hide()
        }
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

    globalDrawer: SideMenu {
        id: drawer

        modules: root.modules
        onAboutToShow: {
            drawer.currentId = root.openModule()
            const view = Data.parse(Shell.homeView())
            drawer.projectName = view?.projects.find(p => p.id === view.open)?.name ?? ""
        }
        onProjectChosen: root.showPage("shell/ProjectChoicePage", {})
        onModuleChosen: entry => root.showModule(entry)
        onSettingsChosen: root.showPage("shell/SettingsPage", {})
        onAboutChosen: root.showPage("shell/AboutPage", {})
    }

    // A failed command: the catalogue text of its kind; the English detail goes to the log.
    footer: Item {
        visible: root.failKey !== "" && !root.errorSeen
        implicitHeight: visible ? failure.implicitHeight : 0

        KanteCallout {
            id: failure
            objectName: "failure"

            width: parent.width
            kind: KanteCallout.Kind.Danger
            autoHide: false
            dismissible: true
            title: Texts.t(root.failKey)
            onDismissed: {
                root.errorSeen = true
                // Seen: it does not come back when another object's failure is solved.
                root.errors[root.failFrom] = ""
            }
        }
    }

    // Also when the data failed to open: the bridge then shows the default choices.
    Component.onCompleted: {
        root.timing.begin("start", root.startEpochMs)
        Shell.open(Platform.dataDir, Platform.outboxDir, Platform.language)
        root.loadPrefs()
        if (Shell.ready) {
            // The password of a project that left the phone (LF-63) goes with it.
            for (const key of JSON.parse(Shell.goneSecrets())) {
                Platform.deleteSecret(key)
            }
            root.syncAtStart()
        }
    }
}
