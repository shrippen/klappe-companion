import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform

// One account per project and the settings of a project: the project page opens its own
// settings page (module section and sync); the menu's settings keep what holds for the app; a
// project without an account may take over another's; the old single account moves once.
// Runs the app's own Main.qml against the test double of the bridge (app/tests/Companion).
TestCase {
    name: "ProjectSettings"
    width: 420
    height: 800
    when: windowShown

    readonly property string otherKey: "webdav p1 anna https://cloud.example/dav/"
    readonly property string ownKey: "webdav anna https://cloud.example/dav/"

    property var win: null

    function init() {
        Platform.secrets = {}
        Platform.broken = false
        Platform.slow = false
        Platform.pending = []
        Platform.deleted = []
        Platform.deleteFails = false
        Shell.homeProjects = [{ id: "p1", name: "Sturmnacht", days: [], takes: 0 }]
        Shell.account = { url: "", user: "", certificates: "roots" }
        Shell.accountOffers = []
        Shell.adopted = []
        Shell.accountMoveList = []
        Shell.movesFinished = 0
        Shell.checkedPassword = ""
        Shell.syncedPassword = ""
        Shell.syncing = false
        Shell.startKey = ""
        Shell.error = ""
    }

    function start() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        Shell.homeProjects = []
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.settled, 15000)
    }

    // The first item below `item` with `name` as object name, or null.
    function byName(item, name) {
        const kids = item.contentItem && item.contentItem !== item ? item.contentItem.children : item.children
        for (let i = 0; i < kids.length; i++) {
            const found = kids[i].objectName === name ? kids[i] : byName(kids[i], name)
            if (found) {
                return found
            }
        }
        return null
    }

    // The first clickable item below `item` with this text, or null.
    function button(item, text) {
        const kids = item.contentItem && item.contentItem !== item ? item.contentItem.children : item.children
        for (let i = 0; i < kids.length; i++) {
            if (kids[i].text === text && typeof kids[i].clicked === "function") {
                return kids[i]
            }
            const found = button(kids[i], text)
            if (found) {
                return found
            }
        }
        return null
    }

    function isPage(name) {
        return String(win.pageStack.currentItem).indexOf(name) === 0
    }

    function accountPage() {
        win.pageStack.push(Qt.resolvedUrl("../qml/shell/AccountPage.qml"), {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        page.reload()

        return page
    }

    function test_the_project_page_opens_the_settings_of_the_project() {
        start()
        win.pageStack.get(0).openProject("p1")
        tryCompare(win.pageStack, "depth", 2, 2000)

        const open = byName(win.pageStack.currentItem, "projectSettings")
        verify(open, "the entry")
        compare(open.text, "ui.project.settings")
        open.clicked()

        tryCompare(win.pageStack, "depth", 3, 2000)
        verify(isPage("ProjectSettingsPage"))
        const page = win.pageStack.currentItem
        tryVerify(() => button(page, "ui.template") !== null, 2000)
        verify(button(page, "ui.lens.list"), "lenses")
        verify(button(page, "ui.filter.list"), "filters")
        byName(page, "syncPage").clicked()
        tryCompare(win.pageStack, "depth", 4, 2000)
        verify(isPage("AccountPage"))
    }

    // The project is renamed on its own page only; the settings carry no name field.
    function hasLabel(item, label) {
        if (item.row && item.row.label === label) {
            return true
        }
        const kids = item.contentItem && item.contentItem !== item ? item.contentItem.children : item.children
        for (let i = 0; i < kids.length; i++) {
            if (hasLabel(kids[i], label)) {
                return true
            }
        }
        return false
    }

    function test_the_settings_have_no_name_field() {
        start()
        win.pageStack.get(0).openProject("p1")
        tryCompare(win.pageStack, "depth", 2, 2000)
        byName(win.pageStack.currentItem, "projectSettings").clicked()
        tryCompare(win.pageStack, "depth", 3, 2000)
        const page = win.pageStack.currentItem
        tryVerify(() => button(page, "ui.template") !== null, 2000)

        verify(hasLabel(page, "ui.project.span"), "the section is loaded")
        verify(!hasLabel(page, "ui.project.name"), "no name field")
    }

    function test_the_app_settings_hold_nothing_of_a_project() {
        start()
        win.showPage("shell/SettingsPage", { app: win })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem

        tryVerify(() => byName(page, "deviceName") !== null, 2000)
        verify(button(page, "✓ Deutsch") !== null || button(page, "Deutsch") !== null, "language")
        verify(button(page, "ui.trash"), "trash")
        verify(button(page, "ui.backup.make"), "backup")
        compare(button(page, "ui.template"), null)
        compare(button(page, "ui.lens.list"), null)
        compare(button(page, "ui.filter.list"), null)
        compare(button(page, "ui.account"), null)
    }

    function test_a_project_without_account_takes_over_another() {
        Shell.accountOffers = [{
            project: "p1", name: "Nachtwache", url: "https://cloud.example/dav/", user: "anna",
            secret_key: otherKey
        }]
        Platform.secrets = {}
        Platform.secrets[otherKey] = "geheim"
        start()
        const page = accountPage()
        const take = byName(page, "adopt")
        verify(take, "the offer")
        verify(take.visible)

        take.clicked()

        tryCompare(Shell, "adopted", ["p1"])
        tryVerify(() => Platform.secrets[ownKey] === "geheim", 2000)
        // The other project keeps its password, and the new account is checked with it.
        compare(Platform.secrets[otherKey], "geheim")
        tryCompare(Shell, "checkedPassword", "geheim")
        compare(page.view.user, "anna")
    }

    function test_an_offer_without_its_password_is_not_taken() {
        Shell.accountOffers = [{
            project: "p1", name: "Nachtwache", url: "https://cloud.example/dav/", user: "anna",
            secret_key: otherKey
        }]
        start()
        const page = accountPage()

        byName(page, "adopt").clicked()

        tryCompare(page, "result", "ui.account.no_password")
        compare(Shell.adopted, [])
        compare(Shell.account.url, "")
    }

    function test_no_offer_shows_while_the_project_has_an_account() {
        Shell.account = { url: "https://cloud.example/dav/", user: "anna", certificates: "roots" }
        Shell.accountOffers = [{
            project: "p1", name: "Nachtwache", url: "https://cloud.example/dav/", user: "anna",
            secret_key: otherKey
        }]
        start()
        const page = accountPage()

        compare(page.view.offers.length, 0)
        compare(byName(page, "adopt"), null)
    }

    function test_signing_out_deletes_only_the_password_of_this_project() {
        Shell.account = { url: "https://cloud.example/dav/", user: "anna", certificates: "roots" }
        Platform.secrets = {}
        Platform.secrets[ownKey] = "geheim"
        Platform.secrets[otherKey] = "andere"
        start()
        const page = accountPage()

        byName(page, "signOut").clicked()

        compare(Shell.account.url, "")
        compare(Platform.deleted, [ownKey])
        compare(Platform.secrets[otherKey], "andere")
    }

    // Review #134: a password that stays in the keystore is told, not "signed out".
    function test_a_failed_delete_is_told() {
        Shell.account = { url: "https://cloud.example/dav/", user: "anna", certificates: "roots" }
        Platform.secrets = {}
        Platform.secrets[ownKey] = "geheim"
        Platform.deleteFails = true
        start()
        const page = accountPage()

        byName(page, "signOut").clicked()

        tryCompare(page, "result", "ui.account.keystore")
        compare(Shell.account.url, "")
    }

    // Review #134: a password read for one account is not used for another.
    function test_a_password_is_not_used_after_the_account_changed() {
        Shell.account = { url: "https://cloud.example/dav/", user: "anna", certificates: "roots" }
        Platform.secrets = {}
        Platform.secrets[ownKey] = "geheim"
        start()
        const page = accountPage()
        Platform.slow = true

        page.check()
        tryVerify(() => Platform.pending.length === 1, 2000)
        Shell.account = { url: "https://other.example/dav/", user: "ben", certificates: "roots" }
        Platform.answer()

        wait(300)
        compare(Shell.checkedPassword, "")
    }

    function test_the_old_password_moves_to_each_project_and_goes_once() {
        Shell.accountMoveList = [{ from: "webdav anna x", to: ["webdav p1 anna x", "webdav p2 anna x"] }]
        Platform.secrets = { "webdav anna x": "geheim" }
        start()

        tryCompare(Shell, "movesFinished", 1)
        compare(Platform.secrets["webdav p1 anna x"], "geheim")
        compare(Platform.secrets["webdav p2 anna x"], "geheim")
        compare(Platform.secrets["webdav anna x"], undefined)
        compare(Platform.deleted, ["webdav anna x"])
    }

    // The second start finds nothing to move, and so touches no password.
    function test_a_second_start_moves_nothing() {
        Shell.accountMoveList = [{ from: "webdav anna x", to: ["webdav p1 anna x"] }]
        Platform.secrets = { "webdav anna x": "geheim" }
        start()
        tryCompare(Shell, "movesFinished", 1)
        win.destroy()
        Platform.deleted = []
        Platform.secrets = { "webdav p1 anna x": "geheim" }

        start()

        wait(300)
        compare(Shell.movesFinished, 1)
        compare(Platform.deleted, [])
        compare(Platform.secrets["webdav p1 anna x"], "geheim")
    }

    function test_a_broken_keystore_stops_the_move_for_the_next_start() {
        Shell.accountMoveList = [{ from: "webdav anna x", to: ["webdav p1 anna x"] }]
        Platform.secrets = { "webdav anna x": "geheim" }
        Platform.broken = true
        start()

        wait(300)
        compare(Shell.movesFinished, 0)
        compare(Shell.accountMoveList.length, 1)
        compare(Platform.secrets["webdav anna x"], "geheim")
    }

    // The old password was never saved: nothing to copy, the move still ends.
    function test_a_move_without_a_saved_password_ends() {
        Shell.accountMoveList = [{ from: "webdav anna x", to: ["webdav p1 anna x"] }]
        start()

        tryCompare(Shell, "movesFinished", 1)
        compare(Platform.secrets["webdav p1 anna x"], undefined)
    }

    // The sync at start waits for the move: its password entry is the new one.
    function test_the_sync_at_start_follows_the_move() {
        Shell.accountMoveList = [{ from: "webdav anna x", to: ["webdav p1 anna x"] }]
        Shell.startKey = "webdav p1 anna x"
        Platform.secrets = { "webdav anna x": "geheim" }
        start()

        tryCompare(Shell, "syncedPassword", "geheim")
        compare(Shell.movesFinished, 1)
    }
}
