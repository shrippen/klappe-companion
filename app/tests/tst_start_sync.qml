import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform

// The sync at start: with a password key from the session the shell reads the secret from the
// keystore and syncs with it; without a key it does nothing; a failure is told as a notice.
TestCase {
    name: "StartSync"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        Platform.secrets = { "webdav anna x": "geheim" }
        Platform.slow = false
        Platform.broken = false
        Platform.pending = []
        Shell.syncing = false
        Shell.syncedPassword = ""
        Shell.startKey = ""
        Shell.goneKeys = []
        Shell.error = ""
        Shell.syncAnswer = JSON.stringify({
            key: "", report: { devices: 1, refused: [], klappe: "", upload: true }
        })
    }

    function start() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.settled, 15000)
    }

    // The text of any item below `item`, e.g. a notice's label.
    function hasText(item, text) {
        if (item.text === text) {
            return true
        }
        const kids = item.children
        for (let i = 0; i < kids.length; i++) {
            if (hasText(kids[i], text)) {
                return true
            }
        }
        return false
    }

    function test_key_reads_the_secret_and_syncs() {
        Shell.startKey = "webdav anna x"
        start()

        tryCompare(Shell, "syncedPassword", "geheim")
    }

    // A project left the phone at this start: its password goes too, no other.
    function test_the_password_of_a_gone_project_is_deleted() {
        Platform.secrets = { "webdav anna x": "geheim", "webdav ben y": "zwei" }
        Platform.deleted = []
        Shell.goneKeys = ["webdav ben y"]
        start()

        compare(Platform.deleted, ["webdav ben y"])
        compare(Object.keys(Platform.secrets), ["webdav anna x"])
        compare(Shell.goneKeys, [])
    }

    function test_a_password_the_keystore_kept_is_tried_again() {
        Platform.deleteFails = true
        Shell.goneKeys = ["webdav ben y"]
        start()
        Platform.deleteFails = false

        compare(Shell.goneKeys, ["webdav ben y"])
    }

    function test_no_key_syncs_nothing() {
        start()

        wait(300)
        compare(Shell.syncedPassword, "")
    }

    function test_missing_password_syncs_nothing() {
        Platform.secrets = {}
        Shell.startKey = "webdav anna x"
        start()

        wait(300)
        compare(Shell.syncedPassword, "")
    }

    // The error bar names it: a tap on the status line must not do nothing.
    function test_missing_password_is_told() {
        Platform.secrets = {}
        Shell.startKey = "webdav anna x"
        start()

        tryVerify(() => hasText(win.overlay.parent, "ui.account.no_password"), 2000)
    }

    function test_keystore_failure_is_told() {
        Platform.broken = true
        Shell.startKey = "webdav anna x"
        start()

        tryVerify(() => hasText(win.overlay.parent, "ui.account.keystore"), 2000)
    }

    // The bar goes with the cause: a password found later clears it and the shell's entry.
    function test_found_password_clears_the_bar() {
        Platform.secrets = {}
        Shell.startKey = "webdav anna x"
        start()
        tryCompare(win, "failKey", "ui.account.no_password", 2000)

        Platform.secrets = { "webdav anna x": "geheim" }
        win.syncNow()

        tryCompare(Shell, "syncedPassword", "geheim")
        compare(win.failKey, "")
        compare(win.errors.shell, "")
    }

    // Review #121: a shell error the password notice covered comes back, not an empty bar.
    function test_found_password_keeps_an_older_shell_error() {
        Platform.secrets = {}
        Shell.startKey = "webdav anna x"
        start()
        Shell.error = "ui.error.server"
        tryCompare(win, "failKey", "ui.error.server", 2000)
        win.syncNow()
        tryCompare(win, "failKey", "ui.account.no_password", 2000)

        Platform.secrets = { "webdav anna x": "geheim" }
        win.syncNow()

        tryCompare(Shell, "syncedPassword", "geheim")
        compare(win.errors.shell, "ui.error.server")
    }

    function test_failure_is_told() {
        Shell.startKey = "webdav anna x"
        Shell.syncAnswer = JSON.stringify({ key: "ui.error.server", report: null })
        start()

        tryVerify(() => hasText(win.overlay.parent, "ui.error.server"), 2000)
    }

    // PR-Agent (#65): a sync started by hand while the keystore answers is not doubled.
    function test_a_sync_started_meanwhile_is_not_doubled() {
        Platform.slow = true
        Shell.startKey = "webdav anna x"
        start()
        tryVerify(() => Platform.pending.length === 1, 2000, "the shell asked the keystore")

        Shell.syncing = true
        Platform.answer()

        compare(Shell.syncedPassword, "", "no second sync")
        Shell.syncing = false
    }

    // Review #134: the password of one project never goes to the account of another.
    function test_a_password_is_not_sent_after_the_project_changed() {
        Platform.slow = true
        Shell.startKey = "webdav anna x"
        start()
        tryVerify(() => Platform.pending.length === 1, 2000, "the shell asked the keystore")

        Shell.startKey = "webdav ben y"
        Platform.answer()

        wait(300)
        compare(Shell.syncedPassword, "", "the password of the other project")
        Shell.startKey = ""
    }
}
