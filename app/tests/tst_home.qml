import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform

// LF-04: the start page. The module's tile and the thumb bar open the day used last; "Foto" and
// "Notiz" begin at once for its newest take, once.
TestCase {
    name: "Home"
    width: 420
    height: 800
    when: windowShown

    readonly property var takes: [
        { id: "t1", slate: { label: "12/1 T1", picture: "12", setup: "1", take: 1 }, incomplete: false },
        { id: "t2", slate: { label: "12/1 T2", picture: "12", setup: "1", take: 2 }, incomplete: false }
    ]
    readonly property var neverClosed: ({ state: "never", text: "" })
    property var win: null
    property var home: null

    function dayWith(takes) {
        Vfx.dayListJson = JSON.stringify([{ id: "d1", name: "DT01" }])
        Vfx.dayViewJson = JSON.stringify({
            id: "d1", name: "DT01", date: "2026-12-10", incomplete: false, takes: takes, splats: [],
            take_count: takes.length, splat_count: 0, open_count: 0, close: neverClosed
        })
    }

    function start(resume) {
        Shell.homeProjects = [{ id: "p1", name: "Nachtfalter", days: [{ id: "d1", name: "DT01", date: "2026-12-10", close: neverClosed }], takes: 2 }]
        Shell.homeResume = resume
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 45000)
        home = win.pageStack.get(0)
        Capture.calls = []
    }

    function resume(open) {
        return { project_id: "p1", project: "Nachtfalter", day_id: "d1", day: "DT01", tile: { takes: 2, open: open } }
    }

    function button(text) {
        const found = []
        const walk = item => {
            for (const child of item.children) {
                if (child.text === text && child.action) {
                    found.push(child)
                }
                walk(child)
            }
        }
        walk(findChild(win, "thumbBar"))
        return found[0] ?? null
    }

    function cleanup() {
        Capture.recording = false
        Capture.canCapture = true
        Capture.calls = []
        while (win && win.pageStack.depth > 1) {
            win.pageStack.pop()
        }
        Shell.homeProjects = []
        Shell.homeResume = null
        Vfx.dayListJson = "[]"
        Vfx.dayViewJson = "null"
    }

    function test_the_tile_shows_the_day_and_opens_it() {
        dayWith(takes)
        start(resume(3))
        const tile = findChild(home, "moduleTile")
        compare(tile.figure, "2")
        verify(tile.hint !== "", "the open ones are named, not only coloured")

        mouseClick(tile)

        tryVerify(() => win.pageStack.currentItem === win.pages.items["vfx/StartPage"], 2000)
        compare(win.pageStack.currentItem.shownTake, "t2")
        wait(50)
        compare(Capture.calls.length, 0, "nothing is captured")
    }

    function test_a_day_without_open_points_has_no_hint() {
        dayWith(takes)
        start(resume(0))
        compare(findChild(home, "moduleTile").hint, "")
    }

    function test_photo_opens_the_camera_once() {
        dayWith(takes)
        start(resume(0))

        mouseClick(button("ui.media.photo"))

        tryVerify(() => Capture.calls.includes("openCamera:vfx:t2"), 2000, "for the newest take")
        tryCompare(win.pageStack, "depth", 3, 2000)
        // Back on the day, and the day opened again by the tile: no second camera.
        win.pageStack.pop(home)
        tryCompare(win.pageStack, "depth", 1, 2000)
        tryVerify(() => !win.pages.inUse["vfx/StartPage"], 2000)
        Capture.calls = []
        home.resumeDay("")
        wait(100)
        verify(!Capture.calls.some(c => c.startsWith("openCamera")))
    }

    function test_note_starts_the_recording() {
        dayWith(takes)
        start(resume(0))

        mouseClick(button("ui.home.note"))

        tryVerify(() => Capture.calls.includes("startVoice:vfx:t2"), 2000)
        wait(700)
        verify(Capture.recording, "the note runs on once the page is in")
    }

    function test_a_day_without_takes_opens_the_sheet() {
        dayWith([])
        start(resume(0))

        mouseClick(button("ui.media.photo"))

        tryVerify(() => win.pageStack.currentItem === win.pages.items["vfx/StartPage"], 2000)
        wait(100)
        verify(!Capture.calls.some(c => c.startsWith("openCamera")), "there is no take to photograph")
    }

    function test_no_note_without_a_microphone() {
        dayWith(takes)
        Capture.canCapture = false
        start(resume(0))
        compare(button("ui.home.note"), null)
        verify(button("ui.media.photo"))
    }

    function test_no_bar_without_a_day() {
        start(null)
        verify(!findChild(win, "thumbBar").visible)
        verify(!findChild(home, "moduleTile").visible)
    }
}
