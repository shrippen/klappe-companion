import QtQuick
import QtTest
import Companion.Bridge

// The shell's pages reach a module only through its entry in Main.qml's module list: a project,
// a day open the pages the entry names, and a module joins its own
// kind of entries by the hook it gives the shell's offers.
// Runs the app's own Main.qml against the test double of the bridge (app/tests/Companion).
TestCase {
    name: "ShellPages"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        Shell.homeProjects = [{ id: "p1", name: "Sturmnacht", days: [], takes: 0 }]
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        Shell.homeProjects = []
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
    }

    // The first object below `item` with the property `prop` of `value` that can be clicked.
    function findButton(item, value) {
        const kids = item.contentItem && item.contentItem !== item ? item.contentItem.children : item.children
        for (let i = 0; i < kids.length; i++) {
            const child = kids[i]
            if (child.text === value && typeof child.clicked === "function") {
                return child
            }
            const found = findButton(child, value)
            if (found) {
                return found
            }
        }
        return null
    }

    function isPage(name) {
        return String(win.pageStack.currentItem).indexOf(name) === 0
    }

    function test_a_project_opens_the_modules_page() {
        win.pageStack.get(0).openProject("p1")

        tryCompare(win.pageStack, "depth", 2, 2000)
        verify(isPage("ProjectPage"))
        compare(win.pageStack.currentItem.projectId, "p1")
    }

    function test_a_day_opens_the_modules_page() {
        win.pageStack.get(0).openDay("p1", "d1")

        tryCompare(win.pageStack, "depth", 2, 2000)
        verify(isPage("StartPage"))
        compare(win.pageStack.currentItem.projectId, "p1")
    }

    // The settings page shows the module's section in place, and pages opened from it go on top.
    function test_the_settings_show_the_modules_section() {
        win.showPage("shell/SettingsPage", { app: win })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        const button = findButton(page, "ui.template")
        verify(button, "the template button")

        button.clicked()

        tryCompare(win.pageStack, "depth", 3, 2000)
        verify(isPage("TemplatePage"))
    }

    function test_the_module_joins_its_own_entries() {
        const comp = Qt.createComponent("../qml/shell/JoinOffers.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const list = createTemporaryObject(comp, win.contentItem, {
            kind: "day",
            join: pair => "joined " + pair.project + " " + pair.first + " " + pair.second
        })

        list.ask("d1", "d2", "DT01", "DT01", "p1")
        list.run()

        compare(list.note, "joined p1 d1 d2")
    }
}
