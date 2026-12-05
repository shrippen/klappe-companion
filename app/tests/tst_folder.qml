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
        Vfx.account = { url: "", user: "" }
        Vfx.klappeFolder = ""
        Vfx.listedPaths = []
        Vfx.listedPassword = ""
        Vfx.folderError = ""
        Vfx.tree = {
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
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
    }

    function openAccount() {
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/AccountPage.qml"), {})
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
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
    }

    function test_lists_the_root_with_the_kept_password() {
        savedAccount()
        const folders = openFolders(openAccount())

        compare(folders.state_, "ok")
        compare(Vfx.listedPaths, [""])
        compare(Vfx.listedPassword, "alt")
        compare(folders.folders.length, 1)
    }

    function test_a_plain_folder_opens() {
        savedAccount()
        const folders = openFolders(openAccount())

        folders.tap(folders.folders[0])

        compare(Vfx.listedPaths, ["", "Filme"])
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
        compare(Vfx.listedPaths, ["", "Filme", "Filme/Archiv", "Filme", ""])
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
        Vfx.folderError = "ui.error.network"

        const folders = openFolders(openAccount())

        compare(folders.state_, "ui.error.network")
    }

    function test_without_kept_password_it_is_named() {
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const account = openAccount()

        account.pick()

        tryCompare(win.pageStack, "depth", 3, 2000)
        compare(win.pageStack.currentItem.state_, "ui.account.no_password")
        compare(Vfx.listedPaths, [])
    }

    function test_typed_password_is_kept_before_the_picker_opens() {
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const account = openAccount()
        const fields = []
        collect(account, fields)
        fields[2].text = "neu"

        const folders = openFolders(account)

        compare(Platform.secrets[key], "neu")
        compare(Vfx.listedPassword, "neu")
        compare(folders.state_, "ok")
    }

    function test_the_pick_does_not_start_a_check_or_sync() {
        savedAccount()
        const account = openAccount()

        openFolders(account)

        compare(Vfx.checkedPassword, "")
        compare(Vfx.syncedPassword, "")
        compare(account.result, "")
    }

    // PR-Agent (#66): a second tap while the keystore still writes opens no second picker.
    function test_a_second_tap_while_saving_opens_one_picker() {
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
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

    // The text fields below `item`, in the order shown.
    function collect(item, out) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.echoMode !== undefined && child.placeholderText !== undefined) {
                out.push(child)
            }
            collect(child, out)
        }
    }
}
