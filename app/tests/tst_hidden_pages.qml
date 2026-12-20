import QtQuick
import QtTest
import Companion.Bridge

// Pages that cannot be seen are not read out: the ones kept in the pool, the ones below the
// page shown. Only the page in sight is for a screen reader.
TestCase {
    name: "HiddenPages"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        tryVerify(() => win.pages.settled, 15000)
    }

    function test_only_the_page_in_sight_is_read_out() {
        tryVerify(() => win.pages.settled, 15000)
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const top = win.pageStack.currentItem
        const below = win.pageStack.get(0)

        tryVerify(() => top.readOut, 2000)
        tryCompare(below, "readOut", false, 2000)
    }

    function test_a_kept_page_is_not_read_out() {
        tryVerify(() => win.pages.settled, 15000)
        const kept = win.pages.items["vfx/TemplatePage"]
        verify(kept, "a kept page")

        compare(kept.readOut, false)
    }

    function test_a_page_over_the_stack_hides_the_stack() {
        tryVerify(() => win.pages.settled, 15000)
        const home = win.pageStack.currentItem
        tryVerify(() => home.readOut, 2000)
        const over = createTemporaryObject(itemComp, this)

        win.pageLayer.page = over

        tryCompare(home, "readOut", false, 2000)
        win.pageLayer.page = null
        tryCompare(home, "readOut", true, 2000)
    }

    Component {
        id: itemComp

        Item {}
    }
}
