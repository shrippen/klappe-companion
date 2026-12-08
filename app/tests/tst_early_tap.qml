import QtQuick
import QtTest
import Companion.Bridge

// NF-08: a tap before PageCache has finished a page asks for the page it is making (or has queued),
// not for a second one built from its file. PageCache is driven by hand (the session is not ready,
// so Main starts no preload): waiting for a passing state raced on fast machines.
TestCase {
    name: "EarlyTap"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function start() {
        Shell.ready = false
        Shell.homeProjects = [{ id: "p1", name: "p1", days: [] }]
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    // The spec of `name` from the module list, queued as the preload would.
    function queue(name) {
        const spec = win.modules[0].preload.find(s => s.name === name)
        win.pages.pending[name] = spec
        return spec
    }

    function cleanup() {
        Shell.ready = true
        Shell.homeProjects = []
    }

    function test_a_page_being_made_is_finished_and_kept() {
        start()
        const spec = queue("vfx/StartPage")
        const comp = Qt.createComponent("../qml/vfx/StartPage.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win.pages.build(spec, comp)
        verify("vfx/StartPage" in win.pages.making, "the page is being made")

        const page = win.pages.take("vfx/StartPage", {})

        verify(page, "the page under construction is returned")
        compare(win.pages.items["vfx/StartPage"], page)
        compare(win.pages.pool.children.length, 1, "one instance")
    }

    function test_a_queued_page_is_made_now_and_kept() {
        start()
        queue("vfx/FieldPage")

        const page = win.pages.take("vfx/FieldPage", { fieldId: "" })

        verify(page, "the queued page is made now")
        compare(win.pages.items["vfx/FieldPage"], page)
        verify(!("vfx/FieldPage" in win.pages.pending), "no longer waiting")
        compare(win.pages.pool.children.length, 1, "one instance")
    }
}
