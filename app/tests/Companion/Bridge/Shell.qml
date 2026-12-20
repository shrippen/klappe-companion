pragma Singleton
import QtQuick

// Test double of the bridge's `Shell` (QML tests, app/tests): the members the pages read, with
// neutral values. Views are JSON strings as in the real bridge; commands do nothing and fail.
// A German text is its key, an English one "en:" and its key.
QtObject {
    id: shell

    property bool ready: true
    property string error: ""
    property string detail: ""
    property int revision: 0
    property string language: "de"
    // Like the calls into Rust, `text` and `numberText` are not tracked by a binding: they read
    // the language from a plain object, not from a property.
    readonly property var current: ({ code: "de" })
    signal failed(string key)
    signal accountChecked(string key)
    signal nextcloudLoginPage(string url)
    signal nextcloudLoginGranted(string url, string user, string password)
    signal nextcloudLoginFailed(string key)
    signal klappeSynced(string answer)
    signal foldersListed(string answer)
    signal removed(string projectId, string kind, string key, string kindText)

    // The projects of the home view; empty unless a test sets them.
    property var homeProjects: []
    property var homeUnreadable: []
    property var homeUnmoved: []
    // "Weiter" of the home view: `{project_id, project, day_id, day, tile: {takes, open}}`.
    property var homeResume: null
    // The open project's id, null for "Kein Projekt"; the first project unless a test sets it.
    property var homeOpen: undefined
    function homeView() {
        const open = shell.homeOpen !== undefined ? shell.homeOpen : (shell.homeProjects[0]?.id ?? null)
        return JSON.stringify({ open: open, resume: shell.homeResume, projects: shell.homeProjects, unreadable: shell.homeUnreadable, unmoved: shell.homeUnmoved })
    }
    // The projects added: `{name, from}`.
    property var added: []
    function addProject(name, from) {
        shell.added = shell.added.concat([{ name: name, from: from }])
        return JSON.stringify({ id: "new", existing: false })
    }
    // "Kein Projekt" was chosen.
    property int closed: 0
    function closeProject() {
        shell.closed++
        shell.homeOpen = null
        return true
    }
    // A test's function called with ("project"|"day", id) as the bridge is entered.
    property var openHook: null
    // False: the session refuses to open.
    property bool openAnswer: true
    function openProject(id) {
        shell.openHook?.("project", id)
        if (shell.openAnswer) {
            shell.homeOpen = id
        }
        return shell.openAnswer
    }
    function openDay(projectId, dayId) { shell.openHook?.("day", dayId); return shell.openAnswer }
    // The join offers and the answer to a rename (`{id, existing}`), set by a test.
    property string joinOffersJson: "[]"
    property string renameAnswer: ""
    property string renamed: ""
    function joinOffers() { return shell.joinOffersJson }
    function renameProject(id, name) {
        shell.renamed = name
        return shell.renameAnswer
    }
    function joinProjects(a, b) {
        return JSON.stringify({ off: [], lenses: [] })
    }
    // The trash page: no deleted entries. `restore` records what it was asked to take back.
    property string trashViewJson: JSON.stringify({ items: [], copies: [] })
    function trashView() { return shell.trashViewJson }
    property var restored: []
    function restore(project, kind, key) {
        shell.restored = [project, kind, key]
        return true
    }

    // The device's name (LF-78): what the settings page shows and the last name it saved.
    property string deviceNameValue: ""
    function deviceName() { return JSON.stringify(shell.deviceNameValue) }
    function setDeviceName(name) {
        shell.deviceNameValue = name
        return true
    }

    // The account page: what it saved and what it handed to the check.
    property var account: ({ url: "", user: "", certificates: "roots" })
    // As a debug build: the page offers to turn the certificate check off.
    property bool debugBuild: false
    property string checkedPassword: ""
    property string checkedCertificates: ""
    function klappeView() {
        return JSON.stringify({ folder: shell.klappeFolder, shots: shell.klappeFolder === "" ? 0 : 5 })
    }
    // The sync status of the project shown (LF-75): `{linked, last, waiting}`.
    property var syncStatusView: ({ linked: false, last: "", waiting: false })
    function syncStatus() { return JSON.stringify(shell.syncStatusView) }
    // The sync: the link, the password it got, and the answer it gives.
    property string klappeFolder: ""
    // Linking fails, as without an open project.
    property bool linkRefused: false
    // A sync is running, started on this page or an earlier one.
    property bool syncing: false
    property string syncedPassword: ""
    property string syncAnswer: JSON.stringify({
        key: "", report: { devices: 1, refused: [], klappe: "", upload: true }
    })

    // The backup (LF-61): the path it gives, "" for a failure, and how often it was made.
    property string backupPath: "/out/backup.json"
    property int backups: 0
    function backup() {
        shell.backups++
        return shell.backupPath
    }

    // What a backup holds and lacks, as the session words it.
    property var contents: ({ has: "1 Projekt, 1 Drehtag, 1 Take", without: ["Ohne die Dateien der Fotos, Sucherbilder und Sprachnotizen", "Ohne Lichtmessungen"] })
    function backupContents() { return JSON.stringify(shell.contents) }
    // A picked file: whether it is a backup, and how often it was taken in.
    property bool backupReadable: true
    property int imported: 0
    function checkBackup(file) { return shell.backupReadable }
    function importFile(file, mode) {
        shell.imported++
        return JSON.stringify({ off: [], offers: [] })
    }

    // The device language the shell handed over at the start.
    property string deviceLang: ""

    function open(dataDir, outboxDir, deviceLang) {
        shell.deviceLang = deviceLang
        return true
    }
    // As the real bridge: a module changed the data.
    function bump() { shell.revision++ }
    // Texts a test wants in full, by key (with their %1); every other text is its key.
    property var templates: ({})
    function text(key) {
        if (shell.templates[key] !== undefined) {
            return shell.templates[key]
        }
        return shell.current.code === "de" ? key : shell.current.code + ":" + key
    }
    function numberText(number) {
        const text = String(number)
        return JSON.stringify(shell.current.code === "de" ? text.replace(".", ",") : text)
    }
    function languagesView() {
        return JSON.stringify([{ value: "de", text: "Deutsch" }, { value: "en", text: "English" }])
    }
    property string lastModule: ""
    function prefsView() { return JSON.stringify({ module: shell.lastModule }) }
    function noteModule(id) { shell.lastModule = id }
    function setPrefs(theme, language) { return false }
    function accountView() {
        const a = shell.account
        return JSON.stringify({ url: a.url, user: a.user, secret_key: "webdav " + a.user + " " + a.url,
            certificates: a.certificates ?? "roots", debug: shell.debugBuild,
            offers: a.url === "" ? shell.accountOffers : [] })
    }
    // The accounts of other projects on offer to a project without one:
    // `[{project, name, url, user, secret_key}]`.
    property var accountOffers: []
    property var adopted: []
    function adoptAccount(project) {
        const offer = shell.accountOffers.find(o => o.project === project)
        if (offer === undefined) {
            shell.error = "ui.error.gone"
            return false
        }
        shell.adopted = shell.adopted.concat([project])
        shell.account = { url: offer.url, user: offer.user, certificates: "roots" }
        shell.revision++
        return true
    }
    function clearAccount() {
        shell.account = { url: "", user: "", certificates: "roots" }
        shell.revision++
        return true
    }
    // The key of the password a sync at start needs; empty: none is due.
    property string startKey: ""
    function startSyncKey() { return shell.startKey }
    // The passwords of projects that left the phone.
    property var goneKeys: []
    function goneSecrets() { return JSON.stringify(shell.goneKeys) }
    function secretGone(key) {
        shell.goneKeys = shell.goneKeys.filter(k => k !== key)
        return true
    }
    function setAccount(url, user) {
        // As the session: a plain http address is refused.
        if (url.startsWith("http://")) {
            shell.error = "ui.error.account_address"
            return false
        }
        shell.account = { url: url, user: user, certificates: shell.account.certificates }
        // Like every saved change of the real bridge: the pages read their views again.
        shell.revision++
        return true
    }
    function setCertificates(check) {
        shell.account = { url: shell.account.url, user: shell.account.user, certificates: check }
        shell.revision++
        return true
    }
    // The Nextcloud login: what it was started with; a test sends the signals itself.
    property string loginServer: ""
    property string loginCertificates: ""
    property int loginsCancelled: 0
    function startNextcloudLogin(server, certificates) {
        shell.loginServer = server
        shell.loginCertificates = certificates
    }
    function cancelNextcloudLogin() { shell.loginsCancelled++ }
    function checkAccount(password, certificates) {
        shell.checkedPassword = password
        shell.checkedCertificates = certificates
        shell.accountChecked("")
    }
    // The server's folders by parent path; a path not in it fails with `folderError`.
    property var tree: ({})
    property string folderError: ""
    // The folders that are a Klappe project themselves (they hold `projekt.toml`).
    property var projectFolders: []
    property string listedPassword: ""
    property var listedPaths: []
    function listFolders(password, certificates, path) {
        shell.listedPassword = password
        shell.listedPaths = shell.listedPaths.concat([path])
        const folders = shell.tree[path]
        const key = shell.folderError !== "" ? shell.folderError : folders === undefined ? "ui.error.account_address" : ""
        shell.foldersListed(JSON.stringify({
            key: key, path: path, folders: key === "" ? folders : [],
            project: key === "" && shell.projectFolders.indexOf(path) >= 0
        }))
    }
    function linkKlappe(folder) {
        if (shell.linkRefused) {
            shell.error = "ui.error.gone"
            return false
        }
        shell.klappeFolder = folder.trim()
        shell.revision++
        return true
    }
    // An empty `syncAnswer` holds the answer back: the sync is still running.
    function syncKlappe(password, certificates) {
        shell.syncedPassword = password
        if (shell.syncAnswer !== "") {
            shell.klappeSynced(shell.syncAnswer)
        }
    }

    // As in Rust: the session switches the catalogue before `language` changes (the tests).
    function switchTo(code) {
        shell.current.code = code
        shell.language = code
    }
}
