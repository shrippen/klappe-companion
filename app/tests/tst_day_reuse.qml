import QtQuick
import QtTest
import Companion.Bridge

// NF-08: the day page is kept by PageCache and shows another day when it is opened again. A
// kept page of the first day must not leak its tab, take, sheet or fill offer into the second.
TestCase {
    name: "DayReuse"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function dayOf(id, takes) {
        return {
            id: id, name: id, date: "2026-12-03", take_count: takes.length, open_count: 0,
            close: { state: "never", text: "" },
            takes: takes.map(t => ({ id: t, slate: { label: t, take: 1 } })),
            splats: []
        }
    }

    // The first item below `item` for which `test` holds.
    function findItem(item, test) {
        for (const child of item.children) {
            if (test(child)) {
                return child
            }
            const found = findItem(child, test)
            if (found) {
                return found
            }
        }
        return null
    }

    function init() {
        Vfx.dayListJson = JSON.stringify([{ id: "day-1", name: "DT01", date: "2026-12-03" }, { id: "day-2", name: "DT02", date: "2026-12-04" }])
        Vfx.dayViewsById = {
            "day-1": JSON.stringify(dayOf("day-1", ["a1", "a2"])),
            "day-2": JSON.stringify(dayOf("day-2", ["b1"]))
        }
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
        Vfx.dayListJson = "[]"
        Vfx.dayViewsById = ({})
    }

    function test_another_day_on_the_kept_page() {
        tryVerify(() => win.pages.items["vfx/StartPage"] !== undefined, 15000)
        tryVerify(() => !win.pages.cool.running, 5000)
        const kept = win.pages.items["vfx/StartPage"]

        win.pages.open(win.pageStack.currentItem, "vfx/StartPage", { projectId: "p", dayId: "day-1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        compare(win.pageStack.currentItem, kept, "kept page pushed")
        compare(kept.shownDay, "day-1")
        compare(kept.shownTake, "a2")

        const pane = findItem(kept, it => it.sheetOpen !== undefined && it.fillOffer !== undefined)
        verify(pane, "take pane")
        kept.openTab(2)
        kept.takeId = "a1"
        pane.sheetOpen = true
        win.pageStack.pop()
        tryCompare(win.pageStack, "depth", 1, 2000)

        win.pages.open(win.pageStack.currentItem, "vfx/StartPage", { projectId: "p", dayId: "day-2" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        compare(win.pageStack.currentItem, kept, "same page again")
        compare(kept.shownDay, "day-2")
        compare(kept.shownTake, "b1")
        compare(kept.tab, 0)
        compare(kept.takeId, "")
        compare(pane.sheetOpen, false)
    }

    function inside(item, root) {
        for (let up = item; up; up = up.parent) {
            if (up === root) {
                return true
            }
        }
        return false
    }

    // The kept page of a day without a take reads nothing and takes no focus until it is opened:
    // its sheet would otherwise take the keyboard from the page in view.
    function test_the_kept_page_is_inert() {
        Vfx.dayListJson = JSON.stringify([{ id: "day-1" }])
        Vfx.dayViewsById = { "day-1": JSON.stringify(dayOf("day-1", [])) }
        win.requestActivate()
        tryVerify(() => win.pages.items["vfx/StartPage"] !== undefined, 15000)
        const kept = win.pages.items["vfx/StartPage"]
        for (let i = 0; i < 40; i++) {
            wait(25)
            verify(!(win.activeFocusItem && inside(win.activeFocusItem, kept)), "focus taken")
        }
        tryVerify(() => !win.pages.cool.running, 5000)
        compare(kept.entered, false)
        compare(kept.shownDay, "")
    }

    // The toasts live in the window's overlay: they go with the page.
    function test_the_toasts_go_with_the_page() {
        tryVerify(() => win.pages.items["vfx/StartPage"] !== undefined, 15000)
        tryVerify(() => !win.pages.cool.running, 5000)
        const kept = win.pages.items["vfx/StartPage"]
        win.pages.open(win.pageStack.currentItem, "vfx/StartPage", { projectId: "p", dayId: "day-1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const pane = findItem(kept, it => it.sheetOpen !== undefined && it.fillOffer !== undefined)
        const strip = findItem(kept, it => it.undo !== undefined && it.owner !== undefined)
        verify(pane && strip, "pane and strip")
        pane.fillOffer.show()
        strip.undo.show()
        compare(pane.fillOffer.shown, true)
        compare(strip.undo.shown, true)

        win.pageStack.pop()
        tryCompare(win.pageStack, "depth", 1, 2000)
        compare(pane.fillOffer.shown, false)
        compare(strip.undo.shown, false)
    }
}
