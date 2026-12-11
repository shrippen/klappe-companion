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
        tryVerify(() => win.pages.settled, 15000)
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

        win.pages.open("vfx/ProjectPage", { projectId: "p2" })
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

    // The offers of the days: the item that has `daysOffered`.
    function joinOffers(item) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            const found = child.daysOffered !== undefined ? child : joinOffers(child)
            if (found) {
                return found
            }
        }
        return null
    }

    function test_the_join_note_does_not_reach_the_next_project() {
        start([project("p1"), project("p2")])
        const kept = win.pages.items["vfx/ProjectPage"]
        win.pages.open("vfx/ProjectPage", { projectId: "p1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const offers = joinOffers(kept)
        verify(offers, "the page has its join offers")
        offers.note = "Zusammengelegt."
        offers.pending = { first: "a", second: "b", project: "p1" }

        win.pageStack.pop()
        tryCompare(win.pageStack, "depth", 1, 2000)
        win.pages.open("vfx/ProjectPage", { projectId: "p2" })
        tryCompare(win.pageStack, "depth", 2, 2000)

        compare(offers.note, "")
        compare(offers.pending, null)
    }

    // NF-08: left in the column, shown off to the side, the page's next first frame took 200 ms
    // on the phone; in the hidden pool it takes 50 ms.
    function test_a_popped_page_goes_back_to_the_pool() {
        start([project("p1"), project("p2")])
        const kept = win.pages.items["vfx/ProjectPage"]
        win.pages.open("vfx/ProjectPage", { projectId: "p1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        compare(kept.visible, true)
        // Past the slide in.
        wait(1000)

        win.pageStack.pop()
        tryCompare(win.pageStack, "depth", 1, 2000)

        tryVerify(() => kept.parent === win.pages.pool, 3000, "back in the pool")
        compare(kept.visible, false)

        win.pages.open("vfx/ProjectPage", { projectId: "p2" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        compare(win.pageStack.currentItem, kept)
        compare(kept.visible, true)
        compare(kept.project.id, "p2")
    }

    // A rename onto the name of p1, taken on the open page of p2: the page shows p1. The kept page
    // is already on top, so it was left on p2 and a new day went into p1.
    function test_opening_another_project_from_its_page_shows_it() {
        start([project("p1"), project("p2")])
        const kept = win.pages.items["vfx/ProjectPage"]
        win.openProject("p2")
        tryCompare(win.pageStack, "depth", 2, 2000)
        const offers = joinOffers(kept)
        offers.note = "Zusammengelegt."

        win.openProject("p1")

        compare(win.pageStack.currentItem, kept)
        compare(kept.projectId, "p1")
        compare(kept.project.id, "p1")
        compare(offers.note, "", "p2's join note is not shown on p1")
    }
}
