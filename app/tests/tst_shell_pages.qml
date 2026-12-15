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
        tryVerify(() => win.pages.settled, 15000)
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
        win.openProject("p1")

        tryCompare(win.pageStack, "depth", 2, 2000)
        verify(isPage("ProjectPage"))
        compare(win.pageStack.currentItem.projectId, "p1")
    }

    function test_a_day_opens_the_modules_page() {
        win.openDay("p1", "d1")

        tryCompare(win.pageStack, "depth", 2, 2000)
        verify(isPage("StartPage"))
        compare(win.pageStack.currentItem.projectId, "p1")
    }

    // The project's settings page shows the module's section in place, and pages opened from it
    // go on top.
    function test_the_project_settings_show_the_modules_section() {
        win.showPage("shell/SettingsPage", { section: "vfx" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        tryVerify(() => findButton(page, "ui.template") !== null, 2000, "the template button")

        // Made beside the page: until it can be used it is not shown, else a tap went nowhere.
        const button = findButton(page, "ui.template")
        verify(!button.visible || findByName(page, "settingsSection").item?.owner, "shown, but a tap does nothing yet")
        tryVerify(() => button.visible, 2000)

        button.clicked()

        tryCompare(win.pageStack, "depth", 3, 2000)
        verify(isPage("TemplatePage"))
    }

    // The languages to choose are the shell's, by their own names; the current one is marked.
    function test_the_settings_list_the_shells_languages() {
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem

        tryVerify(() => findButton(page, "✓ Deutsch") !== null, 2000)
        verify(findButton(page, "English"), "the other language")
    }

    // LF-78: the settings hold the name of this device in the shell's part; it is saved when the
    // field is left.
    function test_the_settings_save_the_name_of_this_device() {
        Shell.deviceNameValue = "Kamera A"
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        tryVerify(() => findByName(page, "deviceName")?.visible, 2000, "the name field")
        const field = findByName(page, "deviceName")
        tryCompare(field, "text", "Kamera A")

        field.text = "VFX-Assistenz"
        field.editingFinished()

        compare(Shell.deviceNameValue, "VFX-Assistenz")
    }

    // NF-02: the name is saved while typing, not only when the field is left.
    function test_the_name_of_this_device_is_saved_while_typing() {
        Shell.deviceNameValue = ""
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        tryVerify(() => findByName(page, "deviceName")?.visible, 2000, "the name field")
        const field = findByName(page, "deviceName")

        field.text = "Ton"
        field.textEdited()

        tryCompare(Shell, "deviceNameValue", "Ton", 3000)
    }

    function findByName(item, name) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            const found = child.objectName === name ? child : findByName(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    // An offer joins the older and the younger day, in this order, of the offer's project.
    function test_a_day_offer_joins_through_the_modules_entry() {
        Shell.homeProjects = [{ id: "p1", name: "Sturmnacht", days: [{ id: "d1", name: "DT01", date: "", close: { state: "never", text: "" } }, { id: "d2", name: "DT01", date: "", close: { state: "never", text: "" } }], takes: 0 }]
        Shell.joinOffersJson = JSON.stringify([{
            kind: "day", name: "DT01", project: "p1", older: "d1", younger: "d2",
            older_size: { days: 0, takes: 1 }, younger_size: { days: 0, takes: 2 }
        }])
        Vfx.joined = []
        win.openProject("p1")
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        const button = findButton(page, "ui.join.offer")
        verify(button, "the offer")

        button.clicked()
        const list = button.parent
        list.run()

        compare(Vfx.joined, ["p1", "d1", "d2"])
        compare(list.note, "ui.join.done")
        Shell.joinOffersJson = "[]"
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
