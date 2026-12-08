import QtQuick
import QtTest
import Companion.Bridge

// NF-08: the project page is kept by PageCache, warmed with the first project of the list, and
// pushed again for the project that is opened. While kept it is not on the stack and leaves
// nothing.
TestCase {
    name: "ProjectReuse"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function project(id) {
        return {
            id: id, name: id, days: [{ id: "d-" + id, name: "DT01", date: "2026-12-03", close: { state: "never", text: "" } }]
        }
    }

    function start(projects) {
        Shell.homeProjects = projects
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
    }

    function cleanup() {
        Shell.homeProjects = []
    }

    function test_the_kept_page_is_warm_and_not_on_the_stack() {
        start([project("p1"), project("p2")])
        const kept = win.pages.items["vfx/ProjectPage"]
        verify(kept, "the project page is kept")

        compare(win.pageStack.depth, 1)
        compare(kept.opened, false)
        compare(kept.projectId, "p1")
        verify(kept.project !== null, "the first project is read")
    }

    function test_the_pushed_page_is_the_kept_one() {
        start([project("p1"), project("p2")])
        const kept = win.pages.items["vfx/ProjectPage"]

        win.pages.open(win.pageStack.currentItem, "vfx/ProjectPage", { projectId: "p2" })
        tryCompare(win.pageStack, "depth", 2, 2000)

        compare(win.pageStack.currentItem, kept)
        compare(kept.opened, true)
        compare(kept.project.id, "p2")
    }

    function test_without_a_project_the_kept_page_leaves_nothing() {
        start([])
        const kept = win.pages.items["vfx/ProjectPage"]
        verify(kept, "the project page is kept")

        compare(win.pageStack.depth, 1)
        compare(kept.gone, false)
    }
}
