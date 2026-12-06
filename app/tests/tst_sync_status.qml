import QtQuick
import QtTest
import Kante
import Companion.Bridge
import Companion.Platform

// LF-75: the status line of the sync (never, synced, waiting, syncing; none without a link), a
// tap on it syncs, and the network coming back syncs when changes wait.
TestCase {
    name: "SyncStatus"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        Platform.secrets = { "webdav anna x": "geheim" }
        Platform.slow = false
        Platform.pending = []
        Platform.online = true
        Shell.syncing = false
        Shell.syncedPassword = ""
        // The start sync is not under test: no key, no start sync.
        Shell.startKey = ""
        Shell.templates = { "ui.sync.last": "Abgeglichen %1" }
        Shell.syncStatusView = { linked: true, last: "", waiting: false }
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
        Shell.templates = {}
        Shell.startKey = ""
    }

    // The status of the page shown; the pages kept ready beside it have no size.
    function status() {
        const all = findAll(win.contentItem, "syncStatus")
        return all.find(item => item.width > 0) ?? all[0] ?? null
    }

    function findAll(item, name) {
        let found = item.objectName === name ? [item] : []
        for (let i = 0; i < item.children.length; i++) {
            found = found.concat(findAll(item.children[i], name))
        }
        return found
    }

    // The text of the line, "" while it is not shown.
    function shown() {
        const item = status()
        return item && item.visible ? item.line() : ""
    }

    function set(view) {
        Shell.syncStatusView = view
        Shell.bump()
    }

    function test_no_link_shows_nothing() {
        set({ linked: false, last: "", waiting: false })

        tryCompare(status(), "visible", false)
        compare(shown(), "")
    }

    function test_never_synced() {
        set({ linked: true, last: "", waiting: true })

        tryCompare(status(), "visible", true)
        compare(shown(), "ui.sync.never")
    }

    function test_synced_shows_the_time() {
        set({ linked: true, last: "14:20", waiting: false })

        tryCompare(status(), "visible", true)
        compare(shown(), "Abgeglichen 14:20")
    }

    function test_waiting_changes() {
        set({ linked: true, last: "14:20", waiting: true })

        tryCompare(status(), "visible", true)
        compare(shown(), "ui.sync.waiting")
    }

    function test_the_line_is_a_full_size_tap_target() {
        set({ linked: true, last: "14:20", waiting: false })

        tryCompare(status(), "visible", true)
        verify(status().height >= KanteStyle.heightLarge)
    }

    function test_syncing_shows_it() {
        set({ linked: true, last: "14:20", waiting: true })
        Shell.syncing = true

        tryCompare(status(), "visible", true)
        compare(shown(), "ui.klappe.syncing")
    }

    function test_tap_starts_a_sync() {
        set({ linked: true, last: "", waiting: false })
        tryCompare(status(), "visible", true)
        Shell.startKey = "webdav anna x"

        // The page row lays the page out a moment after the window shows.
        tryVerify(() => status().width > 0, 3000)
        mouseClick(status())

        tryCompare(Shell, "syncedPassword", "geheim")
    }

    function test_tap_without_account_opens_the_account_page() {
        set({ linked: true, last: "", waiting: false })
        tryCompare(status(), "visible", true)
        Shell.startKey = ""
        const depth = win.pageStack.depth

        tryVerify(() => status().width > 0, 3000)
        mouseClick(status())

        tryCompare(win.pageStack, "depth", depth + 1, 2000)
        verify(String(win.pageStack.currentItem).indexOf("AccountPage") >= 0)
        compare(Shell.syncedPassword, "")
    }

    function test_network_back_with_waiting_changes_syncs() {
        set({ linked: true, last: "14:20", waiting: true })
        Shell.startKey = "webdav anna x"
        Platform.online = false
        wait(100)
        compare(Shell.syncedPassword, "", "offline: nothing yet")

        Platform.online = true

        tryCompare(Shell, "syncedPassword", "geheim")
    }

    function test_network_back_without_waiting_changes_syncs_nothing() {
        set({ linked: true, last: "14:20", waiting: false })
        Shell.startKey = "webdav anna x"
        Platform.online = false

        Platform.online = true

        wait(300)
        compare(Shell.syncedPassword, "")
    }

    // A linked project never uploaded (the start sync failed offline) waits as a whole.
    function test_network_back_before_the_first_sync_syncs() {
        set({ linked: true, last: "", waiting: true })
        Shell.startKey = "webdav anna x"
        Platform.online = false

        Platform.online = true

        tryCompare(Shell, "syncedPassword", "geheim")
    }

    function test_network_back_without_link_syncs_nothing() {
        set({ linked: false, last: "", waiting: true })
        Shell.startKey = "webdav anna x"
        Platform.online = false

        Platform.online = true

        wait(300)
        compare(Shell.syncedPassword, "")
    }

    function test_network_back_while_syncing_does_not_double() {
        set({ linked: true, last: "14:20", waiting: true })
        Shell.startKey = "webdav anna x"
        Shell.syncing = true
        Platform.online = false

        Platform.online = true

        wait(300)
        compare(Shell.syncedPassword, "")
    }
}
