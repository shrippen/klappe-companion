import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform

// The folder picker: folders open, "up" goes back a level, a project is handed to the account
// page's folder field. The password comes from the keystore for each listing.
TestCase {
    name: "Folder"
    width: 420
    height: 800
    when: windowShown

    property var win: null
    readonly property string key: "webdav anna https://cloud.a.example/dav/"

    function init() {
        Platform.secrets = {}
        Platform.slow = false
        Platform.pending = []
        Shell.account = { url: "", user: "" }
        Shell.klappeFolder = ""
        Shell.listedPaths = []
        Shell.listedPassword = ""
        Shell.folderError = ""
        Shell.projectFolders = []
        Shell.tree = {
            "": [{ name: "Filme", path: "Filme", project: false }],
            "Filme": [
                { name: "Wartburg.klappe", path: "Filme/Wartburg.klappe", project: true },
                { name: "Archiv", path: "Filme/Archiv", project: false }
            ],
            "Filme/Archiv": []
        }
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        tryVerify(() => win.pages.settled, 15000)
    }

    function openAccount() {
        win.pageStack.push(Qt.resolvedUrl("../qml/shell/AccountPage.qml"), {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        page.reload()
        return page
    }

    function openFolders(account) {
        account.pick()
        tryCompare(win.pageStack, "depth", 3, 2000)
        return win.pageStack.currentItem
    }

    function savedAccount() {
        Platform.secrets = {}
        Platform.secrets[key] = "alt"
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
    }

    function test_lists_the_root_with_the_kept_password() {
        savedAccount()
        const folders = openFolders(openAccount())

        compare(folders.state_, "ok")
        compare(Shell.listedPaths, [""])
        compare(Shell.listedPassword, "alt")
        compare(folders.folders.length, 1)
    }

    function test_a_plain_folder_opens() {
        savedAccount()
        const folders = openFolders(openAccount())

        folders.tap(folders.folders[0])

        compare(Shell.listedPaths, ["", "Filme"])
        compare(folders.path, "Filme")
        compare(folders.folders.length, 2)
    }

    function test_up_goes_back_one_level() {
        savedAccount()
        const folders = openFolders(openAccount())
        folders.tap(folders.folders[0])
        folders.tap(folders.folders[1])
        compare(folders.path, "Filme/Archiv")

        folders.open(folders.parentOf(folders.path))

        compare(folders.path, "Filme")
        folders.open(folders.parentOf(folders.path))
        compare(folders.path, "")
        compare(Shell.listedPaths, ["", "Filme", "Filme/Archiv", "Filme", ""])
    }

    function test_a_project_is_picked_into_the_folder_field() {
        savedAccount()
        const account = openAccount()
        const folders = openFolders(account)
        folders.tap(folders.folders[0])

        folders.tap(folders.folders[0])

        tryCompare(win.pageStack, "depth", 2, 2000)
        const fields = []
        collect(account, fields)
        compare(fields[3].text, "Filme/Wartburg.klappe")
    }

    function test_a_failure_shows_its_key() {
        savedAccount()
        Shell.folderError = "ui.error.network"

        const folders = openFolders(openAccount())

        compare(folders.state_, "ui.error.network")
    }

    function test_without_kept_password_it_is_named() {
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const account = openAccount()

        account.pick()

        tryCompare(win.pageStack, "depth", 3, 2000)
        compare(win.pageStack.currentItem.state_, "ui.account.no_password")
        compare(Shell.listedPaths, [])
    }

    function test_typed_password_is_kept_before_the_picker_opens() {
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const account = openAccount()
        const fields = []
        collect(account, fields)
        fields[2].text = "neu"

        const folders = openFolders(account)

        compare(Platform.secrets[key], "neu")
        compare(Shell.listedPassword, "neu")
        compare(folders.state_, "ok")
    }

    function test_the_pick_does_not_start_a_check_or_sync() {
        savedAccount()
        const account = openAccount()

        openFolders(account)

        compare(Shell.checkedPassword, "")
        compare(Shell.syncedPassword, "")
        compare(account.result, "")
    }

    // PR-Agent (#66): a second tap while the keystore still writes opens no second picker.
    function test_a_second_tap_while_saving_opens_one_picker() {
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const account = openAccount()
        const fields = []
        collect(account, fields)
        fields[2].text = "neu"
        Platform.slow = true

        account.pick()
        account.pick()
        Platform.answer()

        tryCompare(win.pageStack, "depth", 3, 2000)
        wait(300)
        compare(win.pageStack.depth, 3, "one picker")
    }

    // A visible text below `item` that reads `text`.
    function shown(item, text) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.visible && (child.text === text || shown(child, text))) {
                return true
            }
        }
        return false
    }

    // The owner could only open folders: nothing said what can be picked, nor how.
    function test_a_folder_without_a_project_says_so() {
        savedAccount()
        const folders = openFolders(openAccount())
        verify(shown(folders, "ui.folder.no_project"), "the root holds no project")

        folders.tap(folders.folders[0])
        verify(!shown(folders, "ui.folder.no_project"), "Filme holds Wartburg.klappe")
        verify(shown(folders, "ui.folder.pick_hint"), "a tap on it picks it")

        folders.tap(folders.folders[1])
        verify(shown(folders, "ui.folder.no_project"), "Archiv is empty")
    }

    // The visible button below `item` that reads `text`, null if none.
    function button(item, text) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (!child.visible) {
                continue
            }
            if (child.text === text && typeof child.clicked === "function") {
                return child
            }
            const found = button(child, text)
            if (found) {
                return found
            }
        }
        return null
    }

    // Klappe saved the owner's project into a folder named `klappe`: its `projekt.toml` makes it
    // a project, and the folder shown is picked as it is.
    function test_a_folder_holding_a_project_is_picked_as_it_is() {
        savedAccount()
        Shell.tree["klappe"] = [{ name: "szenen", path: "klappe/szenen", project: false }]
        Shell.tree[""] = Shell.tree[""].concat([{ name: "klappe", path: "klappe", project: false }])
        Shell.projectFolders = ["klappe"]
        const account = openAccount()
        const folders = openFolders(account)
        verify(!button(folders, "ui.folder.pick_here"), "the root is no project")

        folders.tap(folders.folders[1])
        verify(shown(folders, "ui.folder.is_project"), "klappe is a project")
        button(folders, "ui.folder.pick_here").clicked()

        tryCompare(win.pageStack, "depth", 2, 2000)
        const fields = []
        collect(account, fields)
        compare(fields[3].text, "klappe")
    }

    // The account's address leads into the project: its root cannot be linked, and says why.
    function test_a_root_that_is_a_project_says_why_it_is_not_picked() {
        savedAccount()
        Shell.projectFolders = [""]

        const folders = openFolders(openAccount())

        verify(!button(folders, "ui.folder.pick_here"), "the root is not linked")
        verify(shown(folders, "ui.folder.root_project"), "and the page says why")
    }

    // The text fields below `item`, in the order shown.
    function collect(item, out) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.echoMode !== undefined && child.placeholderText !== undefined
                && !child.objectName.startsWith("nextcloud")) {
                out.push(child)
            }
            collect(child, out)
        }
    }
}
