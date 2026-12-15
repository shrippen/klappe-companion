import QtQuick
import QtQuick.Controls
import QtTest
import Companion.Bridge
import Companion.Platform

// One account per project and the settings of a project: the project page opens its own
// settings page (module section and sync); the menu's settings keep what holds for the app; a
// project without an account may take over another's.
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
        Shell.homeOpen = undefined
        Shell.account = { url: "", user: "", certificates: "roots" }
        Shell.accountOffers = []
        Shell.adopted = []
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
        win.openProject("p1")
        tryCompare(win.pageStack, "depth", 2, 2000)

        const open = byName(win.pageStack.currentItem, "projectSettings")
        verify(open, "the entry")
        compare(open.text, "ui.project.settings")
        open.clicked()

        tryCompare(win.pageStack, "depth", 3, 2000)
        verify(isPage("SettingsPage"))
        const page = win.pageStack.currentItem
        tryVerify(() => button(page, "ui.template") !== null, 2000)
        verify(button(page, "ui.lens.list"), "lenses")
        verify(button(page, "ui.filter.list"), "filters")
        byName(page, "settingsTabs").activated(0)
        tryVerify(() => byName(page, "syncPage")?.visible, 2000)
        byName(page, "syncPage").clicked()
        tryCompare(win.pageStack, "depth", 4, 2000)
        verify(isPage("AccountPage"))
    }

    // Text just typed is saved before another tab takes the field away (review of #193).
    function test_a_tab_saves_what_was_just_typed() {
        start()
        Shell.setDeviceName("Alt")
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        tryVerify(() => byName(page, "deviceName")?.visible, 2000)
        wait(700)
        const field = byName(page, "deviceName")
        mouseClick(field)
        field.selectAll()
        for (const key of "neu") {
            keyClick(key)
        }
        byName(page, "settingsTabs").activated(1)
        tryVerify(() => button(page, "ui.template") !== null, 2000)
        compare(JSON.parse(Shell.deviceName()), "neu")
        Shell.setDeviceName("")
    }

    // One tab for the app and one for each module; without a project only what needs none.
    function test_without_a_project_only_what_needs_none_is_set() {
        start()
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        compare(win.pageStack.currentItem.tabs.map(t => t.id).join(), "app,vfx,light,sucher")
        win.pageStack.pop()
        tryCompare(win.pageStack, "depth", 1, 2000)

        Shell.homeOpen = null
        win.showPage("shell/SettingsPage", { section: "vfx" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        compare(page.tabs.map(t => t.id).join(), "app,light")
        compare(page.tab, 0)
        tryVerify(() => byName(page, "deviceName")?.visible, 2000)
        verify(!byName(page, "syncPage").visible, "no project, no sync")
        Shell.homeOpen = undefined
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
        win.openProject("p1")
        tryCompare(win.pageStack, "depth", 2, 2000)
        byName(win.pageStack.currentItem, "projectSettings").clicked()
        tryCompare(win.pageStack, "depth", 3, 2000)
        const page = win.pageStack.currentItem
        tryVerify(() => button(page, "ui.template") !== null, 2000)

        verify(hasLabel(page, "ui.project.span"), "the section is loaded")
        verify(!hasLabel(page, "ui.project.name"), "no name field")
    }

    function test_the_app_settings_hold_nothing_of_a_module() {
        start()
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem

        tryVerify(() => byName(page, "deviceName")?.visible, 2000)
        verify(button(page, "✓ Deutsch") !== null || button(page, "Deutsch") !== null, "language")
        verify(button(page, "ui.trash"), "trash")
        verify(button(page, "ui.backup.make"), "backup")
        compare(button(page, "ui.template"), null)
        compare(button(page, "ui.lens.list"), null)
        compare(button(page, "ui.filter.list"), null)
        verify(button(page, "ui.account").visible, "the open project's sync")
    }

    // Owner, 15.12.2026: a new project may take the settings of another, as a copy.
    function test_a_new_project_can_take_settings() {
        start()
        Shell.added = []
        win.showPage("shell/ProjectChoicePage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        button(page, "+ ui.project.add").clicked()
        const overlay = win.Overlay.overlay
        tryVerify(() => findChild(overlay, "projectCopyFrom") !== null, 2000)
        const from = findChild(overlay, "projectCopyFrom")
        compare(from.currentIndex, 0, "the standard, until one is chosen")
        compare(from.model.length, 1 + Shell.homeProjects.length)
        verify(from.height >= 48, "touch target")
        from.popup.open()
        tryVerify(() => from.popup.opened, 2000)
        tryVerify(() => from.popup.contentItem.itemAtIndex(1) !== null, 2000)
        verify(from.popup.contentItem.itemAtIndex(1).height >= 48, "a row's height: " + from.popup.contentItem.itemAtIndex(1).height)
        from.popup.close()

        from.activated(1)
        compare(from.currentIndex, 1)
        findChild(overlay, "nameField").text = "Teil 2"
        findChild(overlay, "nameField").accepted()
        compare(Shell.added, [{ name: "Teil 2", from: Shell.homeProjects[0].id }])
    }

    // Owner, 15.12.2026: the page says what each setting holds for.
    function test_the_settings_say_whose_they_are() {
        start()
        win.openProject("p1")
        win.showPage("shell/SettingsPage", {})
        const page = win.pageStack.currentItem
        tryVerify(() => byName(page, "phoneScope")?.visible, 2000)
        compare(byName(page, "phoneScope").text, "ui.settings.for_phone")
        compare(byName(page, "syncScope").project, page.project)
        verify(page.project !== "")
        verify(!byName(page, "settingsScope").visible, "the app's section says it itself")

        for (const id of ["vfx", "light", "sucher"]) {
            page.section = id
            verify(byName(page, "settingsScope").visible, id)
            compare(byName(page, "settingsScope").text, "ui.settings.for_project", id)
        }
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
}
