import QtQuick
import QtTest
import Kante
import Companion.Bridge
import Companion.Platform

// Every place that opens another page opens the right one with the right properties. Runs the
// app's own Main.qml against the test double of the bridge (app/tests/Companion). Each part is
// made inside a page on the stack, as in the app.
TestCase {
    name: "OpenPages"
    width: 420
    height: 800
    when: windowShown

    property var win: null
    property var host: null

    function init() {
        Capture.canCapture = true
        Capture.calls = []
        Shell.homeProjects = []
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/StartPage.qml"), { projectId: "p", dayId: "day-1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        host = win.pageStack.currentItem
    }

    function cleanup() {
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.settled, 15000)
    }

    // A part made below the host page.
    function made(file, props) {
        const comp = Qt.createComponent("../qml/vfx/" + file)
        compare(comp.status, Component.Ready, comp.errorString())
        const item = createTemporaryObject(comp, host, props)
        verify(item, file)

        return item
    }

    // The first item or object below `item` (children, data, resources) for which `test` holds.
    function findItem(item, test) {
        const kids = []
        // A Loader's object is no child either.
        const loaded = item.sourceComponent !== undefined && item.item ? [item.item] : []
        for (const list of [item.children, item.resources, item.data, item.contentData, loaded]) {
            for (let i = 0; list && i < list.length; i++) {
                kids.push(list[i])
            }
        }
        for (const child of kids) {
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

    function opened(name) {
        tryCompare(win.pageStack, "depth", 3, 2000)
        compare(String(win.pageStack.currentItem).indexOf(name), 0, String(win.pageStack.currentItem))

        return win.pageStack.currentItem
    }

    function test_the_start_page_opens_the_day_page() {
        host.openDay()

        compare(opened("DayPage").start, host)
    }

    function test_the_head_opens_the_take_list() {
        findItem(host, it => it.objectName === "allTakes").clicked()

        compare(opened("TakeListPage").start, host)
    }

    // Owner, 15.12.2026: the gear holds settings only, and opens those of its module.
    function test_the_gear_opens_the_modules_settings() {
        Shell.homeProjects = [{ id: "p", name: "Nachtwache", days: [], takes: 0 }]
        findItem(host, it => it.objectName === "gearButton").clicked()

        compare(opened("ProjectSettingsPage").module.id, "vfx")
    }

    // NF-04: for gloves (review of #191: "Liste" was 52 x 40).
    function test_the_buttons_of_the_head_are_large_enough() {
        for (const name of ["allTakes", "gearButton"]) {
            const button = findItem(host, it => it.objectName === name)
            verify(button.width >= KanteStyle.unit(48) && button.height >= KanteStyle.unit(48), name + ": " + button.width + " x " + button.height)
        }
    }

    function test_a_lens_row_opens_the_lens_page() {
        const list = made("LensList.qml", { width: 400 })
        list.open("l1")

        compare(opened("LensPage").lensId, "l1")
    }

    function test_a_filter_row_opens_the_filter_page() {
        const list = made("FilterList.qml", { width: 400 })
        list.open("f1")

        compare(opened("FilterPage").filterId, "f1")
    }

    function test_the_photo_button_opens_the_camera_page() {
        const strip = made("MediaStrip.qml", { width: 420, owner: "t1" })
        strip.takePhoto()

        tryVerify(() => win.pageLayer.page !== null, 2000)
        compare(win.pageLayer.page.objectName, "cameraPage")
        compare(win.pageLayer.page.owner, "t1")
        win.pageLayer.close()
    }

    function test_the_empty_filter_cell_opens_the_filter_list() {
        const cell = made("FilterCell.qml", { width: 400, row: { kind: { filters: [] }, value: [] } })
        const none = cell.children.find(c => c.accessibleName === Texts.t("ui.filter.none"))
        verify(none, "button")
        none.clicked()

        opened("FilterListPage")
    }

    function test_the_export_tab_opens_the_close_page() {
        const pane = made("ExportPane.qml", { start: host, width: 420, height: 800 })
        const button = findNamed(pane, "closeStart")
        verify(button, "button")
        button.clicked()

        compare(opened("ClosePage").start, host)
    }

    function findNamed(item, name) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.objectName === name) {
                return child
            }
            const found = findNamed(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    // The owner is the settings page, a ShellPage.
    function test_the_settings_open_their_pages() {
        win.pageStack.push(Qt.resolvedUrl("../qml/shell/AboutPage.qml"), {})
        tryCompare(win.pageStack, "depth", 3, 2000)
        const owner = win.pageStack.currentItem
        const settings = createTemporaryObject(Qt.createComponent("../qml/vfx/ProjectSettings.qml"), owner, { owner: owner })
        verify(settings, "settings")
        settings.push("TemplatePage")

        tryCompare(win.pageStack, "depth", 4, 2000)
        compare(String(win.pageStack.currentItem).indexOf("TemplatePage"), 0)
    }
}
