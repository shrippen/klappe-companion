import QtQuick
import QtTest
import Companion.Bridge

// NF-08: dialogs, menus and the setup sheet are made when first opened, not with the page.
TestCase {
    name: "LazyDialogs"
    width: 420
    height: 800
    when: windowShown

    readonly property var day: ({
        id: "day-1", name: "DT05", date: "2026-12-03", take_count: 1, incomplete: false,
        open_count: 0, close: { state: "never", text: "" },
        takes: [{ id: "t1", slate: { picture: "5", setup: "2", take: 2, label: "5/2 T2" } }],
        splats: []
    })

    function init() {
        Vfx.dayListJson = JSON.stringify([{ id: "day-1", name: "DT05", date: "2026-12-03", close: { state: "never", text: "" } }])
        Vfx.dayViewJson = JSON.stringify(day)
        Shell.homeProjects = [{ id: "p1", name: "Sturmnacht", days: [{ id: "day-1", name: "DT05", date: "2026-12-03", close: { state: "never", text: "" } },
            { id: "day-2", name: "DT06", date: "2026-12-04", close: { state: "never", text: "" } }] }]
    }

    function cleanup() {
        Vfx.dayListJson = "[]"
        Vfx.dayViewJson = "null"
        Shell.homeProjects = []
    }

    function isDialog(object) {
        return object.acceptText !== undefined || typeof object.popup === "function" || object.setupTyped !== undefined
    }

    // The dialogs, menus and sheets made below `item`, also the ones a Loader holds.
    function made(item, found) {
        for (let i = 0; i < item.data.length; i++) {
            const child = item.data[i]
            const loaded = child.sourceComponent !== undefined ? child.item : null
            if (isDialog(child)) {
                found.push(child)
            }
            if (loaded && isDialog(loaded)) {
                found.push(loaded)
            }
            if (child.data) {
                made(child, found)
            }
        }
        return found
    }

    function withProperty(item, name) {
        for (let i = 0; i < item.data.length; i++) {
            const child = item.data[i]
            if (child[name] !== undefined) {
                return child
            }
            const found = child.data ? withProperty(child, name) : null
            if (found) {
                return found
            }
        }
        return null
    }

    function openPage(url, properties) {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        win.pageStack.push(Qt.resolvedUrl(url), properties)
        tryCompare(win.pageStack, "depth", 2, 2000)
        return win
    }

    function settle(win) {
        tryVerify(() => win.pages.cool.running, 5000)
        tryVerify(() => !win.pages.cool.running, 15000)
    }

    function test_project_page() {
        const win = openPage("../qml/vfx/ProjectPage.qml", { projectId: "p1" })
        const page = win.pageStack.currentItem
        tryVerify(() => page.project !== null, 2000)
        compare(made(page, []).length, 0, "no dialog before it is opened")

        const removal = withProperty(page, "question")
        removal.open()
        const dialogs = made(page, [])
        compare(dialogs.length, 1)
        tryVerify(() => dialogs[0].opened, 2000)
        dialogs[0].close()

        const adding = withProperty(page, "propose")
        adding.ask()
        tryVerify(() => made(page, []).some(d => d.opened && d.label !== undefined), 2000)
        settle(win)
    }

    function test_start_page() {
        const win = openPage("../qml/vfx/StartPage.qml", { dayId: "day-1", projectId: "p1" })
        const page = win.pageStack.currentItem
        tryVerify(() => page.day !== null, 2000)
        // The name and time dialogs of the take pane are made with it, as before.
        const own = d => d.chosen === undefined && d.owner === undefined && d.objectName !== "numberDialog"
        compare(made(page, []).filter(own).length, 0, "no question, menu or sheet before they are opened")

        withProperty(page, "question").open()
        const dialogs = made(page, []).filter(own)
        compare(dialogs.length, 1)
        tryVerify(() => dialogs[0].opened, 2000)
        dialogs[0].close()

        const pane = withProperty(page, "sheetOpen")
        verify(pane, "the take pane")
        pane.sheetOpen = true
        tryVerify(() => made(page, []).some(d => d.setupTyped !== undefined && d.open), 2000)
        settle(win)
    }

    function test_day_page() {
        const win = openPage("../qml/vfx/StartPage.qml", { dayId: "day-1", projectId: "p1" })
        const start = win.pageStack.currentItem
        tryVerify(() => start.day !== null, 2000)
        win.pages.open(start, "vfx/DayPage", { start: start })
        tryCompare(win.pageStack, "depth", 3, 2000)
        const page = win.pageStack.currentItem
        compare(made(page, []).length, 0, "no dialog before it is opened")

        withProperty(page, "question").open()
        const dialogs = made(page, [])
        compare(dialogs.length, 1)
        tryVerify(() => dialogs[0].opened, 2000)
        dialogs[0].close()
        settle(win)
    }
}
