import QtQuick
import QtTest
import Kante
import Companion.Bridge

// The side menu (owner, 11.12.2026): Kante like the pages, the modules under the head with a bar
// at the open one, settings and about at the bottom under the thumb.
// Runs the app's own Main.qml against the test double of the bridge (app/tests/Companion).
TestCase {
    name: "SideMenu"
    when: windowShown

    function mainWindow() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null, { width: 393, height: 830 })
        win.show()
        tryVerify(() => win.visible, 2000)
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.settled, 15000)

        return win
    }

    function cleanup() {
        Shell.homeProjects = []
        Shell.homeOpen = undefined
    }

    function openMenu(win) {
        win.globalDrawer.open()
        tryVerify(() => win.globalDrawer.opened, 2000)
        wait(300)
    }

    function entry(win, id) {
        const found = findChild(win.globalDrawer.contentItem, "menu-" + id)
        verify(found, "menu-" + id)

        return found
    }

    function yOf(win, item) {
        return item.mapToItem(win.globalDrawer.contentItem, 0, 0).y
    }

    // Review of #158: from Android 15 the app is drawn under the status and the navigation bar.
    function test_stays_clear_of_the_systems_bars() {
        const win = mainWindow()
        const menu = win.globalDrawer
        menu.parent.SafeArea.additionalMargins.top = 40
        menu.parent.SafeArea.additionalMargins.bottom = 48
        openMenu(win)

        compare(menu.contentItem.mapToItem(null, 0, 0).y, 40)
        compare(menu.contentItem.height, menu.height - 40 - 48)
    }

    // One project for every module (owner, 14.12.2026): always named at the top.
    function test_names_the_open_project_and_opens_the_choice() {
        Shell.homeProjects = [{ id: "p1", name: "Nachtfalter", days: [], takes: 0 }]
        const win = mainWindow()
        openMenu(win)

        const project = entry(win, "project")
        compare(project.text, "Nachtfalter")
        verify(yOf(win, project) < yOf(win, entry(win, "vfx")))
        mouseClick(project)

        tryVerify(() => win.pageStack.currentItem?.objectName === "projectChoicePage", 2000)
        Shell.homeProjects = []
    }

    // Review of #176: a choice from the menu over another project's pages goes back to the start
    // page, so no page of the old project writes into the new one.
    function test_a_choice_over_other_pages_returns_to_the_start() {
        Shell.homeProjects = [{ id: "p1", name: "Nachtfalter", days: [], takes: 0 }, { id: "p2", name: "Wartburg", days: [], takes: 0 }]
        const win = mainWindow()
        win.showPage("shell/AboutPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        openMenu(win)
        mouseClick(entry(win, "project"))
        tryVerify(() => win.pageStack.currentItem?.objectName === "projectChoicePage", 2000)

        win.pageStack.currentItem.choose("p2")

        tryCompare(win.pageStack, "depth", 1, 2000)
        compare(Shell.homeOpen, "p2")
        Shell.homeProjects = []
        Shell.homeOpen = undefined
    }

    function test_without_a_project_says_so() {
        Shell.homeOpen = null
        const win = mainWindow()
        openMenu(win)

        compare(entry(win, "project").text, "ui.project.no_project")
        Shell.homeOpen = undefined
    }

    function test_modules_at_the_top_settings_at_the_bottom() {
        const win = mainWindow()
        openMenu(win)
        const height = win.globalDrawer.contentItem.height

        verify(yOf(win, entry(win, "vfx")) < height / 4, "right under the head")
        verify(yOf(win, entry(win, "light")) > yOf(win, entry(win, "vfx")))
        verify(yOf(win, entry(win, "settings")) > height * 3 / 4, "under the thumb")
        const about = entry(win, "about")
        verify(yOf(win, about) + about.height <= height, "inside the menu")
        for (const id of ["vfx", "light", "settings", "about"]) {
            verify(entry(win, id).height >= 56, id + ": for gloves")
        }
    }

    function test_wide_enough_and_the_page_still_shows() {
        const win = mainWindow()
        openMenu(win)

        const width = win.globalDrawer.contentItem.width
        verify(width >= 300, "room for the entries: " + width)
        verify(width <= win.width - 48, "room to tap it away: " + width)
    }

    function test_the_open_module_is_marked() {
        const win = mainWindow()
        openMenu(win)
        compare(entry(win, "vfx").current, true)
        compare(entry(win, "light").current, false)

        entry(win, "light").clicked()

        tryVerify(() => !win.globalDrawer.drawerOpen, 2000, "the menu closes")
        tryCompare(win.pageStack, "depth", 2, 2000)
        openMenu(win)
        compare(entry(win, "light").current, true)
        compare(entry(win, "vfx").current, false)
    }

    // Android's back takes a page away before the one below slides in: for 0.6 s the window itself
    // shows. It was white (seen on the Pixel 4).
    function test_the_window_behind_the_pages_has_their_colour() {
        const win = mainWindow()

        verify(Qt.colorEqual(win.color, KanteStyle.backgroundColor), String(win.color))
    }

    function test_settings_open_on_top() {
        const win = mainWindow()
        openMenu(win)

        entry(win, "settings").clicked()

        tryVerify(() => !win.globalDrawer.drawerOpen, 2000, "the menu closes")
        tryCompare(win.pageStack, "depth", 2, 2000)
    }
}
