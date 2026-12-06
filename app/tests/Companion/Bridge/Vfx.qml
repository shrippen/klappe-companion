pragma Singleton
import QtQuick

// Test double of the bridge's `Vfx` (QML tests, app/tests): the members the pages read, with
// neutral values. Views are JSON strings as in the real bridge; commands do nothing and fail.
// A German text is its key, an English one "en:" and its key.
QtObject {
    id: vfx

    property bool ready: true
    property string error: ""
    property string detail: ""
    property int revision: 0
    property string language: "de"
    // Like the calls into Rust, `text` and `numberText` are not tracked by a binding: they read
    // the language from a plain object, not from a property.
    readonly property var current: ({ code: "de" })
    signal failed(string key)
    signal removed(string projectId, string kind, string key, string kindText)
    signal accountChecked(string key)
    signal klappeSynced(string answer)
    signal foldersListed(string answer)

    // The account page: what it saved and what it handed to the check.
    property var account: ({ url: "", user: "", certificates: "roots" })
    // As a debug build: the page offers to turn the certificate check off.
    property bool debugBuild: false
    property string checkedPassword: ""
    property string checkedCertificates: ""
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

    // A day without takes: the take view of StartPage has its head, empty state and tabs.
    property string dayListJson: "[]"
    property string dayViewJson: "null"
    // The field page: no field.
    property string fieldViewJson: "null"

    // The device language the shell handed over at the start.
    property string deviceLang: ""

    function open(dataDir, outboxDir, deviceLang) {
        vfx.deviceLang = deviceLang
        return true
    }
    // Texts a test wants in full, by key (with their %1); every other text is its key.
    property var templates: ({})
    function text(key) {
        if (vfx.templates[key] !== undefined) {
            return vfx.templates[key]
        }
        return vfx.current.code === "de" ? key : vfx.current.code + ":" + key
    }

    // The projects of the home view; empty unless a test sets them.
    property var homeProjects: []
    function homeView() { return JSON.stringify({ resume: null, projects: vfx.homeProjects, unreadable: [] }) }
    // The join offers and the answer to a rename (`{id, existing}`), set by a test.
    property string joinOffersJson: "[]"
    property string renameAnswer: ""
    property string renamed: ""
    function joinOffers() { return vfx.joinOffersJson }
    function renameProject(id, name) {
        vfx.renamed = name
        return vfx.renameAnswer
    }
    function joinProjects(a, b) {
        return JSON.stringify({ off: [], lenses: [] })
    }
    function dayList() { return dayListJson }
    function dayView(id) { return dayViewJson }
    function prefsView() { return "{}" }
    function lensList() { return "[]" }
    // The name and details (JSON) of the last lens made, and the id the double gives it.
    property string lensMade: ""
    property string lensDetails: ""
    function addLens(name, details) {
        vfx.lensMade = name
        vfx.lensDetails = details
        return "lens-new"
    }
    // The edits made to a lens, as [id, json] pairs.
    property var lensEdits: []
    function editLens(id, editJson) {
        vfx.lensEdits = vfx.lensEdits.concat([[id, editJson]])
        return true
    }
    function filterList() { return "[]" }
    // The take view of TakePane; `takeViewJson` for any take.
    property string takeViewJson: "null"
    function takeView(id) { return takeViewJson }
    // The splat view of SplatPane, and the field rows of DayPage.
    property string splatViewJson: "null"
    function splatView(id) { return splatViewJson }
    property string dayFieldsJson: "[]"
    function dayFields(id) { return dayFieldsJson }
    function openView(day) { return "null" }
    // The settings of SettingsPage; the first day's names set, and whether the session takes them.
    property string settingsViewJson: "null"
    function settingsView() { return settingsViewJson }
    property var firstDaySet: []
    property bool firstDayTaken: true
    function setFirstDay(name) {
        firstDaySet = firstDaySet.concat([name])
        return firstDayTaken
    }
    function numberText(number) {
        const text = String(number)
        return JSON.stringify(vfx.current.code === "de" ? text.replace(".", ",") : text)
    }
    property string templateViewJson: "null"
    function templateView(level) { return vfx.templateViewJson }
    function fieldView(id) { return fieldViewJson }
    function setPrefs(theme, language) { return false }
    function accountView() {
        const a = vfx.account
        return JSON.stringify({ url: a.url, user: a.user, secret_key: "webdav " + a.user + " " + a.url,
            certificates: a.certificates ?? "roots", debug: vfx.debugBuild })
    }
    // The key of the password a sync at start needs; empty: none is due.
    property string startKey: ""
    function startSyncKey() { return vfx.startKey }
    function setAccount(url, user) {
        // As the session: a plain http address is refused.
        if (url.startsWith("http://")) {
            vfx.error = "ui.error.account_address"
            return false
        }
        vfx.account = { url: url, user: user, certificates: vfx.account.certificates }
        // Like every saved change of the real bridge: the pages read their views again.
        vfx.revision++
        return true
    }
    function setCertificates(check) {
        vfx.account = { url: vfx.account.url, user: vfx.account.user, certificates: check }
        vfx.revision++
        return true
    }
    function checkAccount(password, certificates) {
        vfx.checkedPassword = password
        vfx.checkedCertificates = certificates
        vfx.accountChecked("")
    }
    // The server's folders by parent path; a path not in it fails with `folderError`.
    property var tree: ({})
    property string folderError: ""
    property string listedPassword: ""
    property var listedPaths: []
    function listFolders(password, certificates, path) {
        vfx.listedPassword = password
        vfx.listedPaths = vfx.listedPaths.concat([path])
        const folders = vfx.tree[path]
        const key = vfx.folderError !== "" ? vfx.folderError : folders === undefined ? "ui.error.account_address" : ""
        vfx.foldersListed(JSON.stringify({ key: key, path: path, folders: key === "" ? folders : [] }))
    }
    function klappeView() {
        return JSON.stringify({ folder: vfx.klappeFolder, shots: vfx.klappeFolder === "" ? 0 : 5 })
    }
    function linkKlappe(folder) {
        if (vfx.linkRefused) {
            vfx.error = "ui.error.gone"
            return false
        }
        vfx.klappeFolder = folder.trim()
        vfx.revision++
        return true
    }
    // An empty `syncAnswer` holds the answer back: the sync is still running.
    function syncKlappe(password, certificates) {
        vfx.syncedPassword = password
        if (vfx.syncAnswer !== "") {
            vfx.klappeSynced(vfx.syncAnswer)
        }
    }

    // The shot row of a setup (LF-73): the row given, `null` for none (no Klappe link); the
    // shot the page set last, with the take it was for.
    property string shotRowJson: "null"
    property string shotSet: ""
    property string shotSetFor: ""
    // The answers the last new take was made with, as the page sent them.
    property var madeWith: null
    // The rows of the first-take sheet, and for each field id the row the session gives with a
    // value not yet saved (`setupRow`); "null" for none.
    property var setupFields: []
    property var setupRows: ({})
    function firstSetupView(day) {
        return JSON.stringify({ take_id: null, picture: "", proposed: "1", fields: vfx.setupFields, lens: null })
    }
    function setupRow(day, field, json) {
        return field in vfx.setupRows ? JSON.stringify(vfx.setupRows[field]) : "null"
    }
    function setupProposal(day, picture) { return JSON.stringify("1") }
    function dayProposal() { return JSON.stringify("DT06") }
    function firstTake(day, picture, setup, answers) {
        vfx.madeWith = JSON.parse(answers)
        return "take-1"
    }
    // The slate the page set last: the take, its picture and setup, and its number.
    property var slateSet: null
    function setSlate(takeId, picture, setup, take) {
        vfx.slateSet = { id: takeId, picture: picture, setup: setup, take: take }
        return true
    }
    // The scan the page set last, with the take it was for (LF-17).
    property string splatSet: ""
    property string splatSetFor: ""
    // The last value saved, as [kind, id, field, json].
    property var valueSet: []
    function setValue(kind, id, field, json) {
        vfx.valueSet = [kind, id, field, json]
        return true
    }
    // How many later takes lack the field (QA Q3-05), and the last fill asked for [take, field].
    property int followers: 0
    property var filled: []
    function gapFollowers(takeId, field) { return vfx.followers }
    function fillFollowers(takeId, field) {
        vfx.filled = [takeId, field]
        return true
    }
    function setTakeSplat(takeId, splatId) {
        vfx.splatSetFor = takeId
        vfx.splatSet = splatId
        return true
    }
    function shotRow(picture, setup, takeId) { return shotRowJson }
    function setShot(takeId, text) {
        vfx.shotSetFor = takeId
        vfx.shotSet = text
        return true
    }

    // As in Rust: the session switches the catalogue before `language` changes (the tests).
    function switchTo(code) {
        vfx.current.code = code
        vfx.language = code
    }
}
