import QtQuick
import QtTest
import Companion.Bridge

// NF-08 guard: a page switch stays cheap because of what the module list promises, checked here
// on the real `modules` of Main.qml. (1) A page the module names (`projectPage`, `dayPage`,
// `preload`) is pushed as the kept object, never made anew. (2) No dialog, menu or sheet is made
// with a page before it is opened. (3) A page made from its file on a tap stays under a bound on
// the items it creates.
TestCase {
    name: "PageBudget"
    width: 420
    height: 800
    when: windowShown

    // Items made at the first push of a page built from file, counted on 08.12.2026, plus about
    // 10 %: Day 99, Close 248, TakeList 47, FilterList 58, ProjectSettings 207, Settings 307,
    // Trash 45, Account 284, Filter 80, LensList 58,
    // Lens 119, Folder 51, About 49; Measure 210 on 15.12.2026 (two areas with views to swipe). A new page over the bound makes the push slow: build less
    // up front or keep the page.
    readonly property var bounds: ({
        "vfx/DayPage": { bound: 110, props: "start" },
        "vfx/ClosePage": { bound: 273, props: "start" },
        "vfx/TakeListPage": { bound: 52, props: "start" },
        "vfx/FilterListPage": { bound: 62, props: "" },
        "shell/ProjectSettingsPage": { bound: 228, props: "" },
        "shell/SettingsPage": { bound: 336, props: "app" },
        "shell/TrashPage": { bound: 50, props: "" },
        "shell/AccountPage": { bound: 312, props: "" },
        "vfx/FilterPage": { bound: 88, props: "filter" },
        "vfx/LensListPage": { bound: 64, props: "" },
        "vfx/LensPage": { bound: 131, props: "lens" },
        "shell/FolderPage": { bound: 56, props: "" },
        "shell/AboutPage": { bound: 54, props: "" },
        "licht/MeasurePage": { bound: 231, props: "" }
    })

    property var win: null

    function init() {
        Shell.homeProjects = []
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.settled, 15000)
    }

    function isPopup(object) {
        return object.opened !== undefined && typeof object.open === "function"
    }

    // Everything below `item`: children, data, resources and what a Loader holds.
    function below(item, found) {
        const loaded = item.sourceComponent !== undefined && item.item ? [item.item] : []
        for (const list of [item.children, item.resources, item.data, item.contentData, loaded]) {
            for (let i = 0; list && i < list.length; i++) {
                if (found.indexOf(list[i]) < 0) {
                    found.push(list[i])
                    below(list[i], found)
                }
            }
        }
        return found
    }

    function count(item) {
        let n = 0
        const walk = parent => {
            for (let i = 0; i < parent.children.length; i++) {
                n++
                walk(parent.children[i])
            }
        }
        walk(item)
        return n
    }

    // [name, props] of every page the modules name, once.
    function named() {
        const seen = {}
        const rows = []
        for (const module of win.modules) {
            const add = (name, props) => {
                if (!seen[name]) {
                    seen[name] = true
                    rows.push([name, props])
                }
            }
            if (module.homePage) {
                add(module.homePage, {})
            } else {
                add(module.projectPage, { projectId: "p1" })
                add(module.dayPage, { projectId: "p1", dayId: "day-1" })
            }
            for (const spec of module.preload) {
                add(spec.name, spec.props)
            }
        }
        return rows
    }

    function test_named_pages_are_kept() {
        const rows = named()
        verify(rows.length >= 4, "the module list names pages")
        for (const row of rows) {
            const name = row[0]
            const kept = win.pages.items[name]
            verify(kept, name + " is kept: name it in `preload`")
            compare(made(kept).filter(isPopup).length, 0, name + " makes no dialog, menu or sheet before it is opened")

            const depth = win.pageStack.depth
            win.pages.open(name, row[1])
            if (kept.inLayer) {
                tryCompare(win.pageLayer, "page", kept, 2000)
                win.pageLayer.close()
                tryVerify(() => !win.pages.inUse[name], 2000)
                continue
            }
            tryCompare(win.pageStack, "depth", depth + 1, 2000)
            verify(win.pageStack.currentItem === kept, name + " is pushed as the kept object")
            win.pageStack.pop()
            tryCompare(win.pageStack, "depth", depth, 2000)
            tryVerify(() => !win.pages.inUse[name], 2000)
        }
    }

    function made(item) {
        return below(item, [])
    }

    function test_pages_from_file_stay_small() {
        const start = win.pages.items["vfx/StartPage"]
        win.pages.open("vfx/StartPage", { projectId: "p1", dayId: "day-1" })
        tryVerify(() => win.pageStack.currentItem === start, 2000)
        for (const name in bounds) {
            const props = ({ start: { start: start }, app: { app: win }, lens: { lensId: "l1" }, filter: { filterId: "f1" } })[bounds[name].props] ?? {}
            win.pages.open(name, props)
            tryVerify(() => String(win.pageStack.currentItem).indexOf(name.split("/")[1]) === 0, 2000)
            const items = count(win.pageStack.currentItem)
            verify(items <= bounds[name].bound, name + " made " + items + " items, bound " + bounds[name].bound)
            compare(made(win.pageStack.currentItem).filter(isPopup).length, 0, name + " makes no dialog, menu or sheet before it is opened")
        }
        // Pop the stack back, so the pages go back to the pool before the window goes.
        while (win.pageStack.depth > 1) {
            win.pageStack.pop()
        }
    }
}
