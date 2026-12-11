import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform
import Kante

// LF-76: the day close. The steps run in order (open points, sync, ZIP, backup, share, mark),
// each shows its state in words; no sync without a link; a failed sync does not stop the ZIP and
// the backup; the day is marked only with both files; the mark shows on the export tab.
TestCase {
    name: "CloseDay"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property int openedTab: -1
            property var day: null

            function openTab(index) { openedTab = index }
            function jump(kind, id) {}
        }
    }

    function init() {
        Platform.secrets = { "webdav anna x": "geheim" }
        Platform.slow = false
        Platform.broken = false
        Platform.pending = []
        Shell.syncing = false
        Shell.syncedPassword = ""
        // The start sync is not under test: no key, no start sync.
        Shell.startKey = ""
        Shell.backups = 0
        Shell.backupPath = "/out/backup.json"
        Shell.syncStatusView = { linked: false, last: "", waiting: false }
        Shell.syncAnswer = JSON.stringify({
            key: "", report: { devices: 2, refused: [], klappe: "", upload: true }
        })
        Vfx.exported = 0
        Vfx.closedDays = []
        Vfx.sharedDays = []
        Vfx.closeJson = JSON.stringify({ state: "closed", text: "Tag abgeschlossen 21:40" })
        Shell.account = { url: "", user: "", certificates: "roots" }
        Vfx.error = ""
        Vfx.exportJson = JSON.stringify({ path: "/out/P_DT01.zip", gaps: [] })
        Vfx.openViewJson = JSON.stringify({ items: [{ kind: "take", id: "t1", place: "12/4 T1", missing: [], warnings: [] }] })
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.settled, 15000)
        Vfx.openViewJson = "null"
    }

    function openPage() {
        const start = createTemporaryObject(starter, this)
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/ClosePage.qml"), { start: start })
        tryCompare(win.pageStack, "depth", 2, 2000)

        return win.pageStack.currentItem
    }

    function link() {
        Shell.syncStatusView = { linked: true, last: "", waiting: true }
        Shell.startKey = "webdav anna x"
    }

    function allStates(page, state) {
        return page.order.every(step => page.states[step] === state)
    }

    // The start read of project A answers after project B's day close asked: B syncs with its own
    // password, so the close goes on instead of waiting for a sync that never starts.
    function test_a_close_after_a_project_change_syncs_its_own() {
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined, 15000)
        Platform.slow = true
        Platform.secrets = { "webdav anna x": "geheim", "webdav ben y": "zwei" }
        Shell.syncStatusView = { linked: true, last: "", waiting: true }
        Shell.startKey = "webdav anna x"
        win.requestSync()
        tryVerify(() => Platform.pending.length === 1, 3000, "start read out")
        Shell.startKey = "webdav ben y"
        const page = openPage()
        page.run()
        Platform.slow = false
        Platform.answer()
        tryCompare(Shell, "syncedPassword", "zwei", 3000, "B's own password")
        tryCompare(page.states, "sync", "done", 3000, "the close goes on")
    }

    // The same, but A's read fails (no password for A): B's close is not told A's failure.
    function test_a_failed_read_of_the_old_project_does_not_fail_the_close() {
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined, 15000)
        Platform.slow = true
        Platform.secrets = { "webdav ben y": "zwei" }
        Shell.syncStatusView = { linked: true, last: "", waiting: true }
        Shell.startKey = "webdav anna x"
        win.requestSync()
        tryVerify(() => Platform.pending.length === 1, 3000, "start read out")
        Shell.startKey = "webdav ben y"
        const page = openPage()
        page.run()
        Platform.slow = false
        Platform.answer()
        tryCompare(Shell, "syncedPassword", "zwei", 3000, "B's own password")
        tryCompare(page.states, "sync", "done", 3000, "A's failure does not end B's sync")
    }

    function test_nothing_runs_before_the_tap() {
        const page = openPage()

        verify(allStates(page, "pending"))
        compare(Vfx.exported, 0)
        compare(Shell.backups, 0)
    }

    function test_full_flow_in_order() {
        link()
        // The sync is held back: nothing after it may have run.
        Shell.syncAnswer = ""
        const page = openPage()

        page.run()

        compare(page.states.open, "open")
        compare(page.notes.open, "")
        compare(page.states.sync, "running")
        compare(Shell.syncedPassword, "geheim")
        compare(Vfx.exported, 0)
        compare(Shell.backups, 0)
        compare(page.states.zip, "pending")

        Shell.klappeSynced(JSON.stringify({ key: "", report: { devices: 2, refused: [], klappe: "", upload: true } }))

        for (const step of page.order) {
            compare(page.states[step], step === "share" ? "ready" : step === "open" ? "open" : "done", step)
        }
        compare(Vfx.exported, 1)
        compare(Shell.backups, 1)
        compare(Vfx.closedDays, ["day-1"])
        compare(page.closeMark.text, "Tag abgeschlossen 21:40")
        compare(page.notes.mark, "Tag abgeschlossen 21:40")
        compare(page.running, false)
    }

    function test_without_a_link_the_sync_is_skipped_with_a_note() {
        const page = openPage()

        page.run()

        compare(page.states.sync, "skipped")
        compare(page.notes.sync, "ui.close.no_account")
        compare(Shell.syncedPassword, "")
        compare(page.states.zip, "done")
        compare(page.states.backup, "done")
        compare(page.states.mark, "done")
    }

    function test_linked_without_account_is_skipped_too() {
        Shell.syncStatusView = { linked: true, last: "", waiting: true }
        const page = openPage()

        page.run()

        compare(page.states.sync, "skipped")
        compare(page.notes.sync, "ui.close.no_account")
        compare(page.states.mark, "done")
    }

    function test_an_account_without_a_link_names_the_link() {
        Shell.account = { url: "https://cloud.example/", user: "anna" }
        const page = openPage()

        page.run()

        compare(page.states.sync, "skipped")
        compare(page.notes.sync, "ui.close.not_linked")
    }

    function test_a_failed_sync_does_not_stop_zip_and_backup() {
        link()
        Shell.syncAnswer = JSON.stringify({ key: "ui.error.server", report: null })
        const page = openPage()

        page.run()

        compare(page.states.sync, "failed")
        compare(page.notes.sync, "ui.error.server")
        compare(page.states.zip, "done")
        compare(page.states.backup, "done")
        compare(page.states.mark, "done")
        compare(Vfx.closedDays, ["day-1"])
    }

    function test_no_password_in_the_keystore_fails_the_sync_and_goes_on() {
        link()
        Platform.secrets = {}
        const page = openPage()

        page.run()

        compare(page.states.sync, "failed")
        compare(page.notes.sync, "ui.account.no_password")
        compare(page.states.zip, "done")
        compare(page.states.mark, "done")
    }

    // Audit finding 1: a keystore that does not answer is not "no password saved".
    function test_a_broken_keystore_is_told_as_such() {
        link()
        Platform.broken = true
        const page = openPage()

        page.run()

        compare(page.states.sync, "failed")
        compare(page.notes.sync, "ui.account.keystore")
        compare(page.states.mark, "done")
    }

    function test_a_failed_zip_leaves_the_day_unmarked() {
        Vfx.exportJson = ""
        Vfx.error = "ui.error.gone"
        const page = openPage()

        page.run()

        compare(page.states.zip, "failed")
        compare(page.notes.zip, "ui.error.gone")
        compare(page.states.backup, "done")
        compare(page.states.share, "ready")
        compare(page.states.mark, "failed")
        compare(page.notes.mark, "ui.error.not_closed")
        compare(Vfx.closedDays, [])
        compare(page.closeMark, null)
    }

    function test_a_failed_backup_leaves_the_day_unmarked() {
        Shell.backupPath = ""
        const page = openPage()

        page.run()

        compare(page.states.zip, "done")
        compare(page.states.backup, "failed")
        compare(page.states.mark, "failed")
        compare(Vfx.closedDays, [])
    }

    function test_the_flow_runs_again() {
        const page = openPage()
        page.run()
        compare(page.states.mark, "done")

        page.run()

        compare(Vfx.exported, 2)
        compare(Shell.backups, 2)
        compare(Vfx.closedDays, ["day-1", "day-1"])
        compare(page.states.mark, "done")
    }

    function test_the_states_are_told_in_words() {
        const page = openPage()

        compare(page.stateText("done"), "✓ ui.close.state.done")
        compare(page.stateText("failed"), "✕ ui.close.state.failed")
        compare(page.stateText("skipped"), "– ui.close.state.skipped")
    }

    // Open points get a warning in the step, not a check mark; no second "Offen: n" line.
    function test_open_points_show_a_warning_instead_of_a_check() {
        const page = openPage()

        page.run()

        compare(page.stateText("open"), "! ui.close.open_state")
        compare(page.stateColor("open"), KanteStyle.warningColor)
        compare(findNamed(page, "closeNote").text, "")
    }

    function test_no_open_points_keep_the_check() {
        Vfx.openViewJson = JSON.stringify({ items: [] })
        const page = openPage()

        page.run()

        compare(page.states.open, "done")
        compare(page.notes.open, "ui.close.open_none")
        compare(page.stateText("done"), "✓ ui.close.state.done")
    }

    function test_the_open_points_do_not_block_and_can_be_shown() {
        const page = openPage()

        page.run()

        compare(page.openCount, 1)
        compare(page.states.mark, "done")
        page.showOpen()
        compare(page.start.openedTab, 2)
    }

    function test_share_is_ready_until_every_file_was_shared_or_saved() {
        const page = openPage()
        page.run()
        compare(page.states.share, "ready")

        findNamed(page, "zipShare").finished()
        compare(page.states.share, "ready", "the backup is still not shared")

        findNamed(page, "backupShare").finished()
        compare(page.states.share, "done")
    }

    // The recheck of QA round 4: "closed" was green with the ZIP still on the phone.
    function test_the_mark_warns_until_the_zip_was_shared() {
        Vfx.closeJson = JSON.stringify({ state: "unshared", text: "Tag abgeschlossen 21:40, ZIP noch nicht geteilt" })
        const page = openPage()
        page.run()
        compare(findNamed(page, "closeMark").kind, KanteCallout.Kind.Warn)

        findNamed(page, "zipShare").finished()

        compare(Vfx.sharedDays, ["day-1"])
        compare(findNamed(page, "closeMark").kind, KanteCallout.Kind.Ok)
        compare(page.closeMark.text, "Tag abgeschlossen 21:40")
        compare(page.notes.mark, "Tag abgeschlossen 21:40", "the step says the same")
    }

    // The recheck of QA round 4: "backup done" did not say that the photos are not in it.
    function test_the_backup_says_what_it_lacks() {
        const page = openPage()

        page.run()

        compare(findNamed(page, "closeBackupWithout0").text, "Ohne Fotos und Sprachnotizen")
    }

    function test_the_open_button_is_hidden_while_the_flow_runs() {
        link()
        Shell.syncAnswer = ""
        const page = openPage()

        page.run()

        compare(page.running, true)
        compare(findNamed(page, "showOpen").visible, false)
        Shell.klappeSynced(JSON.stringify({ key: "", report: { devices: 1 } }))
        compare(page.running, false)
        compare(findNamed(page, "showOpen").visible, true)
    }

    function test_a_running_sync_is_waited_for_and_an_own_one_follows() {
        link()
        Shell.syncing = true
        Shell.syncAnswer = ""
        const page = openPage()

        page.run()

        compare(page.states.sync, "running")
        compare(Shell.syncedPassword, "", "no second sync while one runs")
        Shell.syncing = false
        Shell.klappeSynced(JSON.stringify({ key: "", report: { devices: 1 } }))
        compare(Shell.syncedPassword, "geheim", "an own sync starts after it")
        compare(page.states.sync, "running", "the earlier sync does not count")
        compare(Vfx.exported, 0)

        Shell.klappeSynced(JSON.stringify({ key: "", report: { devices: 3 } }))

        compare(page.states.sync, "done")
        compare(Vfx.exported, 1)
        compare(page.states.mark, "done")
    }

    // The mark reaches the export tab by the reread after the close, not by a hand-set view.
    function test_the_mark_reaches_the_export_tab_after_the_flow() {
        const never = { state: "never", text: "" }
        Vfx.dayListJson = JSON.stringify([{ id: "day-1", name: "DT01", date: "2026-12-01", close: never }])
        Vfx.dayViewJson = JSON.stringify({ id: "day-1", name: "DT01", date: "2026-12-01", take_count: 0,
            splat_count: 0, open_count: 0, incomplete: false, takes: [], splats: [], close: never })
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/StartPage.qml"), { projectId: "p", dayId: "day-1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const startPage = win.pageStack.currentItem
        startPage.openTab(3)
        tryVerify(() => startPage.day !== null, 2000)
        compare(findNamed(startPage, "closeMark").visible, false)

        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/ClosePage.qml"), { start: startPage })
        tryCompare(win.pageStack, "depth", 3, 2000)
        win.pageStack.currentItem.run()
        win.pageStack.pop()
        tryCompare(win.pageStack, "depth", 2, 2000)

        tryCompare(findNamed(startPage, "closeMark"), "visible", true, 2000)
        compare(findNamed(startPage, "closeMark").text, "Tag abgeschlossen 21:40")
        Vfx.dayListJson = "[]"
        Vfx.dayViewJson = "null"
    }

    function test_the_export_tab_shows_the_mark() {
        const start = createTemporaryObject(starter, this)
        start.day = { close: { state: "closed", text: "Tag abgeschlossen 21:40" } }
        const comp = Qt.createComponent("../qml/vfx/ExportPane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const pane = createTemporaryObject(comp, win.contentItem, { start: start, width: 420, height: 800 })

        const mark = findNamed(pane, "closeMark")
        verify(mark.visible)
        compare(mark.text, "Tag abgeschlossen 21:40")
    }

    function test_the_export_tab_shows_nothing_for_a_day_never_closed() {
        const start = createTemporaryObject(starter, this)
        start.day = { close: { state: "never", text: "" } }
        const comp = Qt.createComponent("../qml/vfx/ExportPane.qml")
        const pane = createTemporaryObject(comp, win.contentItem, { start: start, width: 420, height: 800 })

        verify(!findNamed(pane, "closeMark").visible)
        verify(findNamed(pane, "closeStart").visible)
    }

    // Shared from the export tab it counts too, and the file just shared keeps its name there.
    function test_sharing_in_the_export_tab_counts() {
        const unshared = { state: "unshared", text: "Tag abgeschlossen 21:40, ZIP noch nicht geteilt" }
        Vfx.dayListJson = JSON.stringify([{ id: "day-1", name: "DT01", date: "2026-12-01", close: unshared }])
        Vfx.dayViewJson = JSON.stringify({ id: "day-1", name: "DT01", date: "2026-12-01", take_count: 0,
            splat_count: 0, open_count: 0, incomplete: false, takes: [], splats: [], close: unshared })
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/StartPage.qml"), { projectId: "p", dayId: "day-1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const startPage = win.pageStack.currentItem
        startPage.openTab(3)
        tryVerify(() => startPage.day !== null, 2000)
        const share = findNamed(startPage, "zipShare")
        compare(findNamed(startPage, "closeMark").kind, KanteCallout.Kind.Warn)

        share.ready()
        share.finished()

        compare(Vfx.sharedDays, ["day-1"])
        tryCompare(findNamed(startPage, "closeMark"), "kind", KanteCallout.Kind.Ok, 2000)
        compare(share.path, "/out/P_DT01.zip")
        Vfx.dayListJson = "[]"
        Vfx.dayViewJson = "null"
    }

    function test_the_day_list_of_the_project_shows_the_marks() {
        const never = { state: "never", text: "" }
        const closed = { state: "closed", text: "Tag abgeschlossen 21:40" }
        const changed = { state: "changed", text: "Tag abgeschlossen 21:40, danach geändert" }
        const unshared = { state: "unshared", text: "Tag abgeschlossen 21:40, ZIP noch nicht geteilt" }
        Shell.homeProjects = [{ id: "p", name: "P", takes: 3, days: [
            { id: "d1", name: "DT01", date: "2026-12-01", close: closed },
            { id: "d2", name: "DT02", date: "2026-12-02", close: changed },
            { id: "d3", name: "DT03", date: "2026-12-03", close: never },
            { id: "d4", name: "DT04", date: "2026-12-04", close: unshared }
        ] }]
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/ProjectPage.qml"), { projectId: "p" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        page.reload()

        const marks = findAllNamed(page, "dayClose", [])
        compare(marks.length, 4)
        compare(marks.map(m => m.visible), [true, true, false, true])
        compare(marks.map(m => m.Accessible.name), [closed.text, changed.text, "", unshared.text])
        compare([marks[0].text, marks[1].text, marks[3].text], ["✓", "!", "!"])
        Shell.homeProjects = []
    }

    function findAllNamed(item, name, found) {
        const kids = item.contentItem && item.contentItem !== item ? [item.contentItem] : []
        for (const child of kids.concat(Array.from(item.children))) {
            if (child.objectName === name && !found.includes(child)) {
                found.push(child)
            }
            findAllNamed(child, name, found)
        }
        return found
    }

    function findNamed(item, name) {
        if (item.objectName === name) {
            return item
        }
        const kids = item.contentItem && item.contentItem !== item ? [item.contentItem] : []
        for (const child of kids.concat(Array.from(item.children))) {
            const found = findNamed(child, name)
            if (found) {
                return found
            }
        }
        return null
    }
}
