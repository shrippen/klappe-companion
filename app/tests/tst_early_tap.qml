import QtQuick
import QtTest
import Companion.Bridge

// NF-08: a tap before PageCache has finished a page asks for the page it is making (or has queued),
// not for a second one built from its file.
TestCase {
    name: "EarlyTap"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    // `ready`: the state of PageCache to wait for before the tap.
    function start(ready) {
        Shell.homeProjects = [{ id: "p1", name: "p1", days: [] }]
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(ready, 15000)
    }

    function settle() {
        tryVerify(() => Object.keys(win.pages.items).length === 4 && !win.pages.cool.running, 15000)
        compare(win.pages.pool.children.length, 4, "one instance per kept page")
    }

    function cleanup() {
        Shell.homeProjects = []
    }

    function test_a_page_being_made_is_finished_and_kept() {
        // The first page has left the queue and is not kept yet: it is being made.
        start(() => win.pages.queue.length > 0 && win.pages.queue.length < 4 && Object.keys(win.pages.items).length === 0)
        const page = win.pages.take("vfx/StartPage", {})
        verify(page, "the page under construction is returned")
        compare(win.pages.items["vfx/StartPage"], page)
        settle()
        compare(win.pages.items["vfx/StartPage"], page)
    }

    function test_a_queued_page_is_made_now_and_kept() {
        // Making has begun and the last page waits; the others may be kept already (they are
        // made fast enough that waiting for none kept missed the moment now and then).
        start(() => win.pages.queue.length < 4 && "vfx/FieldPage" in win.pages.pending && !("vfx/FieldPage" in win.pages.making))
        const page = win.pages.take("vfx/FieldPage", { fieldId: "" })
        verify(page, "the queued page is made now")
        settle()
        compare(win.pages.items["vfx/FieldPage"], page)
    }
}
