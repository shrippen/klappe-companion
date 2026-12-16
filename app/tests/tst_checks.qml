import QtQuick
import QtTest
import QtQuick.Controls
import Companion.Bridge

// The project's list of checks before the shoot, changed from the settings (owner, 15.12.2026).
TestCase {
    name: "Checks"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        Shell.homeProjects = [{ id: "p1", name: "Wartburg", days: [], dates: "", error: "" }]
        Light.ownChecks = null
        Light.calls = []
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.settled, 45000)
    }

    function cleanup() {
        Shell.homeProjects = []
        while (win.pageStack.depth > 1) {
            win.pageStack.pop()
        }
    }

    function find(name) {
        return findChild(win.pageStack.currentItem, name)
    }

    function all(item, name, found) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.objectName === name && child.visible) {
                found.push(child)
            }
            all(child, name, found)
        }
        return found
    }

    function fields(name) {
        return all(win.pageStack.currentItem, name, [])
    }

    function opened() {
        win.pages.open("shell/SettingsPage", { section: "light" })
        tryVerify(() => find("checksEdit")?.visible, 3000)
        wait(700)
        find("checksEdit").clicked()
        tryVerify(() => win.pageStack.currentItem.objectName === "checksPage", 2000)
        wait(700)
        return win.pageStack.currentItem
    }

    function type(field, text) {
        mouseClick(field)
        field.selectAll()
        for (const key of text) {
            keyClick(key)
        }
    }

    function names() {
        return fields("checkName").map(f => f.text)
    }

    function test_a_check_is_added_and_taken_off() {
        opened()
        compare(names(), ["Stoff ohne Falten", "Boden hell"])
        verify(!find("checksReset").visible, "the standard one")
        verify(!find("checkAdd").enabled, "no name yet")

        type(find("checkNew"), "Marker")
        find("checkAdd").clicked()
        compare(names(), ["Stoff ohne Falten", "Boden hell", "Marker"])
        compare(find("checkNew").text, "")

        fields("checkRemove")[0].clicked()
        compare(names(), ["Boden hell", "Marker"])

        find("checksReset").clicked()
        findChild(win.pageStack.currentItem, "checksResetAsk").accepted()
        compare(names(), ["Stoff ohne Falten", "Boden hell"])
    }

    // Review of #203: a name typed and not added was gone with the page, without a word.
    function test_a_new_name_is_added_when_the_page_is_left() {
        opened()
        type(find("checkNew"), "Marker")
        win.pageStack.pop()
        tryVerify(() => Light.ownChecks?.some(c => c.name === "Marker") ?? false, 2000)
        compare(Light.ownChecks.length, 3)
    }

    // Review of #203: it went into the project chosen from here.
    function test_a_new_name_stays_with_its_project() {
        opened()
        type(find("checkNew"), "Marker")
        win.pages.open("shell/ProjectChoicePage")
        tryVerify(() => Light.ownChecks?.some(c => c.name === "Marker") ?? false, 2000, "before another is chosen")
    }

    // Review of #203: reached by the tab key beside another page, this one is never the current.
    function test_a_new_name_typed_beside_another_page_is_added() {
        opened()
        const page = win.pageStack.currentItem
        win.pageStack.currentIndex = win.pageStack.depth - 2
        const field = findChild(page, "checkNew")
        field.text = "Marker"
        win.pageStack.pop()
        tryVerify(() => Light.ownChecks?.some(c => c.name === "Marker") ?? false, 2000)
        compare(Light.ownChecks.length, 3)
    }

    function test_a_name_is_kept_while_typed() {
        opened()
        type(fields("checkName")[1], "Boden")
        tryVerify(() => Light.ownChecks?.[1].name === "Boden", 2000)
        verify(fields("checkName")[1].activeFocus, "typing goes on")

        // None is not kept: the last one is back.
        fields("checkName")[1].selectAll()
        keyClick(Qt.Key_Delete)
        wait(700)
        compare(Light.ownChecks[1].name, "Boden")
        keyClick(Qt.Key_Return)
        tryVerify(() => names()[1] === "Boden", 1000)
    }

    // A tap on another row while the pause runs keeps the name with its own.
    function test_a_row_taken_off_takes_no_other_name() {
        opened()
        type(fields("checkName")[0], "Falten")
        fields("checkRemove")[0].clicked()
        wait(700)
        compare(names(), ["Boden hell"])
        compare(Light.ownChecks.map(c => c.name), ["Boden hell"])
    }

    // Found on the phone, 15.12.2026: a long name showed its end, the rows stood in from the edge.
    function test_a_long_name_shows_its_beginning() {
        Light.ownChecks = [{ id: "a", name: "Wandlicht getrennt vom Licht der Person und ohne jeden Schatten", done: false }]
        const page = opened()
        const field = fields("checkName")[0]
        compare(field.cursorPosition, 0)
        compare(field.mapToItem(page, 0, 0).x, find("checkNew").mapToItem(page, 0, 0).x)
    }

    function test_what_is_tapped_is_large_enough() {
        const page = opened()
        for (const name of ["checkName", "checkRemove", "checkNew", "checkAdd"]) {
            const one = fields(name)[0]
            verify(one.height >= 48, name + " is " + one.height)
            const at = one.mapToItem(page, 0, 0)
            verify(at.x >= 0 && at.x + one.width <= page.width, name + " lies inside")
        }
    }
}
