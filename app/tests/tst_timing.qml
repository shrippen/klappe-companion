import QtQuick
import QtTest
import Companion.Bridge
import "../qml/shell"

// Timing (NF-08): every measurement ends, also when the window has nothing to draw after the
// tap, and one left alone never makes the next one wrong.
TestCase {
    id: tc
    name: "Timing"
    when: windowShown

    Timing {
        id: timing
        window: null
    }
    SignalSpy {
        id: spy
        target: timing
        signalName: "measured"
    }

    function initTestCase() {
        timing.window = tc.Window.window
    }

    function test_a_tap_with_nothing_to_draw_still_ends() {
        wait(100)
        spy.clear()

        timing.begin("idle")

        tryCompare(spy, "count", 1, 2000, "the measurement of an idle window ended")
        compare(spy.signalArguments[0][0], "idle")
    }

    function test_two_taps_are_measured_apart() {
        wait(100)
        spy.clear()

        timing.begin("first")
        tryCompare(spy, "count", 1, 2000)
        wait(500)
        timing.begin("second")
        tryCompare(spy, "count", 2, 2000)

        compare(spy.signalArguments[1][0], "second")
        verify(spy.signalArguments[1][1] < 400, "the second counts from its own tap")
    }

    // The tap counts from before the bridge call, which may write files and bump the revision.
    function test_opening_a_project_is_measured_from_the_tap() {
        Shell.homeProjects = [{ id: "p", name: "P", days: [{ id: "d", name: "DT01", date: "2026-12-10", close: { state: "never", text: "" } }] }]
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        win.pageStack.push(Qt.resolvedUrl("../qml/shell/ProjectsPage.qml"), {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const seen = []
        Shell.openHook = (kind, id) => seen.push(kind + ":" + ("push:vfx/ProjectPage" in win.timing.pending))

        win.openProject("p")

        Shell.openHook = null
        compare(seen, ["project:true"], "the measurement runs while the bridge is entered")
        tryVerify(() => win.pages.cool.running, 5000)
        tryVerify(() => !win.pages.cool.running, 15000)
    }

    function findItem(item, test) {
        if (test(item)) {
            return item
        }
        for (const child of item.children) {
            const found = findItem(child, test)
            if (found) {
                return found
            }
        }
        return null
    }

    // A window on the project list, with one project.
    function listWindow() {
        Shell.homeProjects = [{ id: "p", name: "P", days: [{ id: "d", name: "DT01", date: "2026-12-10", close: { state: "never", text: "" } }] }]
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        win.pageStack.push(Qt.resolvedUrl("../qml/shell/ProjectsPage.qml"), {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        return win
    }

    function test_opening_a_day_is_measured_from_the_tap() {
        const win = listWindow()
        const seen = []
        Shell.openHook = (kind, id) => seen.push(kind + ":" + ("push:vfx/StartPage" in win.timing.pending))

        win.openDay("p", "d")

        Shell.openHook = null
        compare(seen, ["day:true"], "the measurement runs while the bridge is entered")
        tryCompare(win.pageStack, "depth", 3, 2000)
        compare(String(win.pageStack.currentItem).indexOf("StartPage"), 0)
        tryVerify(() => !win.pages.cool.running, 15000)
    }

    // The session says no: no page, no measurement left running.
    function test_a_refused_project_or_day_opens_nothing() {
        const win = listWindow()
        Shell.openAnswer = false

        win.openProject("p")
        win.openDay("p", "d")

        Shell.openAnswer = true
        compare(win.pageStack.depth, 2)
        verify(!("push:vfx/ProjectPage" in win.timing.pending))
        verify(!("push:vfx/StartPage" in win.timing.pending))
    }

    // The project page opens its days.
    function test_the_project_page_opens_a_day_measured() {
        const win = listWindow()
        win.openProject("p")
        tryCompare(win.pageStack, "depth", 3, 2000)
        const page = win.pageStack.currentItem
        const seen = []
        Shell.openHook = (kind, id) => seen.push(kind + ":" + ("push:vfx/StartPage" in win.timing.pending))

        findItem(page, it => it.accessibleName === "DT01" && typeof it.clicked === "function").clicked()

        Shell.openHook = null
        compare(seen, ["day:true"])
        tryCompare(win.pageStack, "depth", 4, 2000)
        compare(String(win.pageStack.currentItem).indexOf("StartPage"), 0)
    }

    function test_a_refused_day_of_the_project_page_opens_nothing() {
        const win = listWindow()
        win.openProject("p")
        tryCompare(win.pageStack, "depth", 3, 2000)
        Shell.openAnswer = false

        findItem(win.pageStack.currentItem, it => it.accessibleName === "DT01" && typeof it.clicked === "function").clicked()

        Shell.openAnswer = true
        compare(win.pageStack.depth, 3)
        verify(!("push:vfx/StartPage" in win.timing.pending))
    }

    function test_a_lap_needs_a_running_measurement() {
        timing.lap("never-begun", "x")
        timing.begin("lapped")
        timing.lap("lapped", "bridge")
        verify("lapped" in timing.pending, "a lap does not end it")
        tryVerify(() => !("lapped" in timing.pending), 2000)
    }

    // A tap whose bridge call said no pushes nothing: no line, nothing left running.
    function test_a_cancelled_measurement_logs_nothing() {
        wait(100)
        spy.clear()
        timing.begin("refused")

        timing.cancel("refused")

        verify(!("refused" in timing.pending))
        wait(300)
        compare(spy.count, 0)
        compare(timing.open, 0)
    }
}
