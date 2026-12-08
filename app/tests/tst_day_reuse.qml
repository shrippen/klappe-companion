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

    // A take view with one text field.
    function takeViewOf(id) {
        return JSON.stringify({
            id: id, day_id: "day-1", slate: { picture: "1", setup: "1", take: 1, label: "1/1 T1" },
            time: "2026-12-03T10:00:00+01:00", previous: null, next: null, last: null,
            setup_id: "s1", fields: [{ id: "f_text", label: "Text", kind: { name: "text", group: "texts",
                whole_row: false, options: [], lenses: [], filters: [] }, value: null, changed: false,
                gap: false, required: false, suggestions: [] }],
            setup_fields: [], shot: null, splat: null, incomplete: false, changed_count: 0, warnings: []
        })
    }

    function init() {
        Vfx.takeViewJson = takeViewOf("a1")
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
        Vfx.takeViewJson = "null"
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

    // The first cell (an item with `fid`) below `item`, null if none.
    function firstCell(item) {
        return findItem(item, it => it.fid !== undefined)
    }

    // The kept page is warmed with a day: its cells are built, but it enters nothing, opens no
    // sheet and takes no focus from the page in view.
    function test_the_kept_page_is_warm_but_inert() {
        win.requestActivate()
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
        const kept = win.pages.items["vfx/StartPage"]
        tryVerify(() => firstCell(kept) !== null, 5000, "cells are built")
        compare(kept.shownDay, "day-2")
        compare(kept.entered, false)
        compare(kept.opened, false)
        compare(findItem(kept, it => it.sheetOpen !== undefined && it.fillOffer !== undefined).sheetOpen, false)

        // Warmed again, as PageCache does at start, while a field of the page in view has focus.
        const input = createTemporaryObject(textInput, win.contentItem)
        input.forceActiveFocus()
        verify(input.activeFocus, "the visible page's field has focus")
        kept.warm()
        kept.reselect()
        wait(100)

        compare(kept.entered, false)
        verify(!(win.activeFocusItem && inside(win.activeFocusItem, kept)), "focus taken")
        verify(input.activeFocus, "the visible page's field keeps its focus")
    }

    // A day without a take stays closed while kept, too.
    function test_the_kept_page_of_an_empty_day_opens_no_sheet() {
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
        compare(findItem(kept, it => it.sheetOpen !== undefined && it.fillOffer !== undefined).sheetOpen, false)
    }

    // Opening a day on the warmed page builds no cell again.
    function test_opening_a_day_keeps_the_cells() {
        tryVerify(() => win.pages.items["vfx/StartPage"] !== undefined, 15000)
        tryVerify(() => !win.pages.cool.running, 5000)
        const kept = win.pages.items["vfx/StartPage"]
        tryVerify(() => firstCell(kept) !== null, 5000)
        const before = firstCell(kept)

        win.pages.open(win.pageStack.currentItem, "vfx/StartPage", { projectId: "p", dayId: "day-1" })
        tryCompare(win.pageStack, "depth", 2, 2000)

        compare(win.pageStack.currentItem, kept)
        verify(firstCell(kept) === before, "the same cell")
        compare(kept.entered, true)
    }

    Component {
        id: textInput

        TextInput {
            width: 100
            height: 20
        }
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
