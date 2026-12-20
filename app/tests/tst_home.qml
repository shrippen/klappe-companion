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
            take_count: takes.length, open_count: 0, close: neverClosed
        })
    }

    // A take with more fields than fit on the page.
    function longTake() {
        const fields = Array.from({ length: 24 }, (_, i) => ({
            id: "f" + i, label: "f" + i, kind: { name: "text", group: "texts", whole_row: true, options: [],
                lenses: [], filters: [] }, value: null, changed: false, gap: false, required: false, suggestions: []
        }))
        Vfx.takeViewJson = JSON.stringify({
            id: "t2", day_id: "d1", slate: takes[1].slate, time: "2026-12-10T10:00:00+01:00", time_text: "10:00",
            previous: null, next: null, last: null, setup_id: "s1", fields: fields, setup_fields: [], shot: null,
            splat: null, incomplete: false, changed_count: 0, warnings: [], media: []
        })
    }

    // The whole item is in sight of the list it scrolls in.
    function inSight(item) {
        let view = item.parent
        while (view && view.contentY === undefined) {
            view = view.parent
        }
        const top = item.mapToItem(view, 0, 0).y
        return item.visible && top >= 0 && top + item.height <= view.height
    }

    // A text input the list shows.
    function inputInSight(list) {
        const inputs = []
        const walk = item => {
            for (const child of item.children) {
                if (child.cursorPosition !== undefined && inSight(child)) {
                    inputs.push(child)
                }
                walk(child)
            }
        }
        walk(list.contentItem)
        verify(inputs.length > 0)
        return inputs[0]
    }

    function start(resume) {
        Shell.homeProjects = [{ id: "p1", name: "Nachtfalter", days: [{ id: "d1", name: "DT01", date: "2026-12-10", close: neverClosed }], takes: 2 }]
        Shell.homeResume = resume
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.settled, 45000)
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
        Capture.starting = false
        Shell.templates = ({})
        Capture.calls = []
        win?.pageLayer.close()
        while (win && win.pageStack.depth > 1) {
            win.pageStack.pop()
        }
        Shell.homeProjects = []
        Shell.homeResume = null
        Shell.homeOpen = undefined
        Shell.lastModule = ""
        Sucher.lastPlaceValue = null
        Shell.closed = 0
        Vfx.dayListJson = "[]"
        Vfx.dayViewJson = "null"
        Vfx.takeViewJson = "null"
    }

    // The signs of Android's status bar follow it: dark on dark with the phone in light mode.
    // The offscreen platform has no scheme to set, so the window's own value is looked at.
    function test_the_system_hears_the_apps_theme() {
        start(null)
        compare(win.systemScheme, Qt.ColorScheme.Dark)
        win.prefs = { theme: "light" }
        compare(win.systemScheme, Qt.ColorScheme.Light)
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

    // One project for every module: the start page names it, "Wechseln" picks another or none.
    function test_the_open_project_is_named_and_can_be_left() {
        dayWith(takes)
        start(resume(0))
        compare(findChild(home, "openProject").accessibleName, "Nachtfalter")

        mouseClick(findChild(home, "changeProject"))
        tryVerify(() => win.pageStack.currentItem?.objectName === "projectChoicePage", 2000)
        findChild(win.pageStack.currentItem, "noProjectChoice").clicked()

        compare(Shell.closed, 1)
        tryCompare(win.pageStack, "depth", 1, 2000)
        Shell.homeResume = null
        Shell.bump()
        tryCompare(findChild(home, "openProject"), "accessibleName", "ui.project.no_project", 2000)
        compare(findChild(home, "moduleTile").hint, "ui.home.choose_project")
    }

    function test_without_a_project_the_tile_asks_for_one() {
        start(null)
        Shell.homeOpen = null
        Shell.bump()
        tryCompare(findChild(home, "moduleTile"), "hint", "ui.home.choose_project", 2000)

        mouseClick(findChild(home, "moduleTile"))

        tryVerify(() => win.pageStack.currentItem?.objectName === "projectChoicePage", 2000)
        const choices = []
        const walk = item => {
            for (const child of item.children) {
                if (child.objectName === "projectChoice" && child.visible) {
                    choices.push(child)
                }
                walk(child)
            }
        }
        walk(win.pageStack.currentItem)
        compare(choices.length, 1)
        choices[0].clicked()
        compare(Shell.homeOpen, "p1", "chosen for every module")
        tryCompare(win.pageStack, "depth", 1, 2000)
    }

    function test_a_day_without_open_points_has_no_hint() {
        dayWith(takes)
        start(resume(0))
        compare(findChild(home, "moduleTile").hint, "")
    }

    // The words on the thumb bar, in their order.
    function bar() {
        const found = []
        const walk = item => {
            for (const child of item.children) {
                if (child.action && child.visible) {
                    found.push(child.text)
                }
                walk(child)
            }
        }
        walk(findChild(win, "thumbBar"))
        return found.join()
    }
    function backHome() {
        win.pageStack.pop(home)
        tryCompare(win.pageStack, "depth", 1, 2000)
        wait(700)
    }

    // Owner, 15.12.2026: the thumb bar holds the actions of the module used last.
    function test_the_thumb_bar_follows_the_module_used_last() {
        dayWith(takes)
        start(resume(0))
        compare(bar(), "ui.media.photo,ui.home.take,ui.home.note", "the first module to begin with")

        win.showModule(win.modules.find(m => m.id === "light"))
        compare(Shell.lastModule, "light")
        backHome()
        compare(bar(), "ui.light.mode.monitor,ui.light.mode.greenscreen,ui.home.pictures")
        for (const [word, green] of [["ui.light.mode.greenscreen", true], ["ui.light.mode.monitor", false]]) {
            mouseClick(button(word))
            tryCompare(win.pageStack.currentItem, "objectName", "measurePage", 2000)
            compare(Light.lookValue.greenscreen, green, word)
            backHome()
        }
        // Opened by its tile it is in the mode used last.
        Light.lookValue = Object.assign({}, Light.lookValue, { greenscreen: true })
        win.showModule(win.modules.find(m => m.id === "light"))
        compare(Light.lookValue.greenscreen, true)
        backHome()
        mouseClick(button("ui.home.pictures"))
        tryVerify(() => win.pageStack.currentItem === win.pages.items["licht/ListPage"], 2000)
        backHome()

        home.resumeDay("")
        compare(Shell.lastModule, "vfx")
        backHome()
        compare(bar(), "ui.media.photo,ui.home.take,ui.home.note")
    }

    // A shooting day names no location: the last one a still was taken at stands in for it.
    function test_the_thumb_bar_of_the_sucher_goes_to_the_last_location() {
        dayWith(takes)
        Shell.lastModule = "sucher"
        start(resume(0))
        compare(bar(), "ui.home.pictures,ui.sucher.open", "no still with a location yet")

        Sucher.lastPlaceValue = { id: "a-hof", name: "Burghof" }
        Shell.bump()
        tryVerify(() => bar() === "ui.home.pictures,ui.sucher.open,ui.home.last_place", 2000)
        mouseClick(button("ui.home.last_place"))
        tryCompare(win.pageStack.currentItem, "objectName", "finderPage", 2000)
        compare(win.pageStack.currentItem.placeName, "Burghof")
        // "BILDER" there leads to that location's stills, not to the start page (review of #192).
        wait(700)
        win.pageStack.currentItem.showKept()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["sucher/PlacePage"], 2000)
        compare(win.pageStack.currentItem.place, "a-hof")
        backHome()
        mouseClick(button("ui.sucher.open"))
        tryCompare(win.pageStack.currentItem, "objectName", "finderPage", 2000)
        compare(win.pageStack.currentItem.place, "")
    }

    // Review of #192: who only looks at the pictures comes back without the camera.
    function test_the_pictures_of_the_thumb_bar_go_back_to_the_start_page() {
        dayWith(takes)
        for (const [module, list] of [["light", "licht/ListPage"], ["sucher", "sucher/ListPage"]]) {
            Shell.lastModule = module
            start(resume(0))
            for (const back of [() => win.pageStack.currentItem.back(), () => win.pageStack.goBack()]) {
                mouseClick(button("ui.home.pictures"))
                tryVerify(() => win.pageStack.currentItem === win.pages.items[list], 2000)
                wait(700)
                back()
                tryVerify(() => win.pageStack.currentItem === home, 2000, list)
                wait(700)
            }
            // From the camera it still leads back to the camera.
            win.showModule(win.modules.find(m => m.id === module))
            win.pageStack.currentItem.swap("ListPage", {})
            wait(700)
            win.pageStack.currentItem.back()
            verify(win.pageStack.currentItem.objectName !== "", "a camera page")
            backHome()
            win.destroy()
        }
    }

    // Review of #192: the second tap of a double tap hit the page that was opening.
    function test_a_double_tap_on_the_thumb_bar_opens_one_page() {
        dayWith(takes)
        Shell.lastModule = "light"
        start(resume(0))
        for (const gap of [0, 60, 250]) {
            FixedCamera.calls = []
            const spot = button("ui.light.mode.monitor").mapToItem(win.contentItem, 20, 20)
            mouseClick(win.contentItem, spot.x, spot.y)
            wait(gap)
            mouseClick(win.contentItem, spot.x, spot.y)
            wait(700)
            compare(win.pageStack.currentItem.objectName, "measurePage", "gap " + gap)
            compare(FixedCamera.calls.filter(c => c === "open").length, 1, "gap " + gap)
            backHome()
        }
    }

    // Review of #192: the menu's entry counts as use too.
    function test_the_menu_brings_the_first_modules_thumb_bar_back() {
        dayWith(takes)
        Shell.lastModule = "light"
        start(resume(0))
        win.showModule(win.modules[0])
        tryVerify(() => bar() === "ui.media.photo,ui.home.take,ui.home.note", 2000)
    }

    function test_without_a_project_the_thumb_bar_holds_what_needs_none() {
        Shell.lastModule = "sucher"
        start(null)
        Shell.homeOpen = null
        Shell.bump()
        tryVerify(() => !findChild(win, "thumbBar").visible, 2000)

        win.showModule(win.modules.find(m => m.id === "light"))
        backHome()
        verify(findChild(win, "thumbBar").visible)
        compare(bar(), "ui.light.mode.monitor,ui.light.mode.greenscreen,ui.home.pictures")
    }

    function test_photo_opens_the_camera_once() {
        dayWith(takes)
        start(resume(0))

        mouseClick(button("ui.media.photo"))

        tryVerify(() => Capture.calls.includes("openCamera:vfx:t2"), 2000, "for the newest take")
        tryVerify(() => win.pageLayer.page !== null, 2000)
        // Back on the day, and the day opened again by the tile: no second camera.
        win.pageLayer.close()
        win.pageStack.pop(home)
        tryCompare(win.pageStack, "depth", 1, 2000)
        tryVerify(() => !win.pages.inUse["vfx/StartPage"], 2000)
        Capture.calls = []
        home.resumeDay("")
        wait(100)
        verify(!Capture.calls.some(c => c.startsWith("openCamera")))
    }

    // The person must see that it records, and the button that ends it, though both are at the end
    // of a list that scrolls.
    function test_a_running_note_is_in_sight() {
        dayWith(takes)
        longTake()
        start(resume(0))

        mouseClick(button("ui.home.note"))

        const page = win.pages.items["vfx/StartPage"]
        tryVerify(() => Capture.recording, 2000)
        wait(700)
        verify(inSight(findChild(page, "stopButton")), "the stop button")
        verify(inSight(findChild(page, "recordingTime")), "the time")

        // The day opened again starts at the top.
        Capture.recording = false
        win.pageStack.pop(home)
        tryVerify(() => !win.pages.inUse["vfx/StartPage"], 2000)
        home.resumeDay("")
        tryVerify(() => win.pageStack.currentItem === page, 2000)
        compare(findChild(page, "takeFields").contentY, 0)
    }

    // Opened again after the system's back it is the kept page, not one made anew from its file
    // (NF-08).
    function test_the_kept_page_opens_after_the_systems_back() {
        dayWith(takes)
        start(resume(0))
        const kept = win.pages.items["vfx/StartPage"]
        for (const round of [1, 2, 3]) {
            home.resumeDay("")
            tryVerify(() => win.pageStack.currentItem !== home, 2000)
            wait(700)
            verify(win.pageStack.currentItem === kept, "round " + round)
            compare(win.pageStack.depth, 2)
            verify(kept.opened, "it reads its data")
            win.pageStack.goBack()
            tryVerify(() => win.pageStack.currentItem === home, 2000)
            wait(700)
        }
    }

    // The menu opens its pages from the last one on the stack: the one that back has closed.
    function test_the_menu_opens_a_page_after_the_systems_back() {
        dayWith(takes)
        start(resume(0))
        home.resumeDay("")
        tryVerify(() => win.pageStack.currentItem !== home, 2000)
        wait(700)
        win.pageStack.goBack()
        tryVerify(() => win.pageStack.currentItem === home, 2000)

        win.showPage("shell/AboutPage", {})

        tryVerify(() => String(win.pageStack.currentItem).startsWith("AboutPage"), 2000)
        compare(win.pageStack.depth, 2)
        win.pageStack.goBack()
        tryVerify(() => win.pageStack.currentItem === home, 2000)
    }

    // The system's back closes a page as "‹" does: what the page ends or frees, ends then.
    function test_the_systems_back_ends_a_running_note() {
        dayWith(takes)
        start(resume(0))
        mouseClick(button("ui.home.note"))
        tryVerify(() => Capture.recording, 2000)
        wait(700)

        win.pageStack.goBack()

        tryVerify(() => !Capture.recording, 2000, "nothing records unseen")
        compare(win.pageStack.depth, 1)
    }

    // In a wide window (desktop, tablet) two pages stand side by side: the note's page stays, its
    // note runs on. Made narrow the window shows only the page before, so the note's page goes.
    function test_a_note_ends_when_the_window_gets_narrow() {
        dayWith(takes)
        start(resume(0))
        win.width = 830
        mouseClick(button("ui.home.note"))
        tryVerify(() => Capture.recording, 2000)
        wait(700)
        verify(win.pageStack.wideMode)

        win.pageStack.goBack()
        wait(700)
        verify(Capture.recording, "still in sight")
        compare(win.pageStack.depth, 2)

        win.width = 420

        tryVerify(() => !Capture.recording, 2000, "nothing records unseen")
        compare(win.pageStack.depth, 1)
    }

    // Three pages, two fit: the third is only a strip after the second back.
    function test_a_note_pushed_out_of_a_wide_window_ends() {
        dayWith(takes)
        start(resume(0))
        win.width = 830
        win.showPage("vfx/ProjectPage", { projectId: "p1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        wait(700)
        win.showPage("vfx/StartPage", { projectId: "p1", dayId: "d1", wish: "voice" })
        tryVerify(() => Capture.recording, 2000)
        wait(700)

        win.pageStack.goBack()
        wait(700)
        verify(Capture.recording, "the window has a column for it")
        win.pageStack.goBack()

        tryVerify(() => !Capture.recording, 2000, "nothing records unseen")
        compare(win.pageStack.depth, 2)
    }

    // QA Q4-01: the strip of a day page made ahead in the pool had no page stack.
    function test_the_photo_button_of_the_kept_day_opens_the_camera() {
        dayWith(takes)
        longTake()
        start(resume(0))
        mouseClick(button("ui.home.take"))
        tryCompare(win.pageStack, "depth", 2, 2000)
        wait(700)

        findChild(win.pageStack.currentItem, "mediaStrip").takePhoto()

        tryVerify(() => win.pageLayer.page !== null, 2000, "the camera page")
        compare(win.pageLayer.page.objectName, "cameraPage")
        compare(win.pageLayer.page.title, Texts.t("ui.media.photo") + " · 12/1 T2", "what the photo is for")
    }

    function test_back_from_the_kept_day_ends_its_note() {
        dayWith(takes)
        start(resume(0))
        mouseClick(button("ui.home.take"))
        tryCompare(win.pageStack, "depth", 2, 2000)
        wait(700)
        findChild(win.pageStack.currentItem, "mediaStrip").startVoice()
        tryVerify(() => Capture.recording, 2000)

        win.pageStack.pop()

        tryVerify(() => !Capture.recording, 2000, "nothing records unseen")
    }

    function test_photo_again_after_the_systems_back_has_its_camera() {
        dayWith(takes)
        start(resume(0))
        mouseClick(button("ui.media.photo"))
        tryVerify(() => win.pageLayer.opened, 2000)
        wait(700)
        win.requestActivate()
        tryVerify(() => win.active, 2000)
        // Qt takes Android's back for a popup as Escape is taken here.
        keyClick(Qt.Key_Escape)
        tryVerify(() => Capture.calls.includes("closeCamera"), 2000, "the camera is freed")
        wait(700)
        Capture.calls = []

        findChild(win.pageStack.currentItem, "mediaStrip").takePhoto()

        wait(700)
        compare(Capture.calls, ["openCamera:vfx:t2"], "the camera stays open")
    }

    function test_the_back_button_works_after_the_systems_back() {
        dayWith(takes)
        start(resume(0))
        win.showPage("vfx/ProjectPage", { projectId: "p1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        win.showPage("shell/AboutPage", {})
        tryCompare(win.pageStack, "depth", 3, 2000)
        wait(700)
        win.pageStack.goBack()
        wait(700)

        // As the "‹" of the page's head.
        win.pageStack.pop()

        tryVerify(() => win.pageStack.currentItem === home, 2000)
    }

    // The kept page must not take up the field typed in before: it would scroll there.
    function test_a_note_is_in_sight_after_typing_and_back() {
        dayWith(takes)
        longTake()
        start(resume(0))
        const page = win.pages.items["vfx/StartPage"]
        home.resumeDay("")
        tryVerify(() => win.pageStack.currentItem === page, 2000)
        wait(700)
        inputInSight(findChild(page, "takeFields")).forceActiveFocus()

        for (const round of [1, 2]) {
            // The system's back.
            win.pageStack.goBack()
            tryVerify(() => win.pageStack.currentItem === home, 2000)
            wait(700)
            Capture.recording = false
            mouseClick(button("ui.home.note"))
            tryVerify(() => Capture.recording, 2000)
            wait(700)
            verify(inSight(findChild(win.pageStack.currentItem, "stopButton")), "round " + round)
        }
    }

    // The recheck of QA round 4: the first take of a new setup opened in the middle, the changed
    // lens out of sight.
    function test_a_new_setup_starts_at_the_top() {
        dayWith(takes)
        longTake()
        start(resume(0))
        home.resumeDay("")
        tryVerify(() => win.pageStack.currentItem !== home, 2000)
        wait(700)
        const page = win.pageStack.currentItem
        const pane = findChild(page, "takePane")
        const list = findChild(page, "takeFields")
        list.contentY = 200
        pane.sheetOpen = true
        tryVerify(() => findChild(page, "newSetupSheet") !== null, 2000)

        findChild(page, "newSetupSheet").closed()
        compare(list.contentY, 200, "closed without a new take it stays")

        pane.sheetOpen = true
        findChild(page, "newSetupSheet").go()
        compare(list.contentY, 0)
        compare(pane.sheetOpen, false)
    }

    // Typing in a field ends the stay at the media: the field must not leave when the note comes in.
    function test_a_field_typed_in_stays_in_sight() {
        dayWith(takes)
        longTake()
        start(resume(0))
        mouseClick(button("ui.home.note"))
        tryVerify(() => Capture.recording, 2000)
        wait(700)
        const page = win.pages.items["vfx/StartPage"]
        const list = findChild(page, "takeFields")
        inputInSight(list).forceActiveFocus()
        wait(50)
        const before = list.contentY

        const view = JSON.parse(Vfx.takeViewJson)
        view.media = Array.from({ length: 8 }, (_, i) => ({ id: "m" + i, kind: "voice", file: "/m", time_text: "10:0" + i }))
        Vfx.takeViewJson = JSON.stringify(view)
        Vfx.changed()
        wait(300)

        verify(list.contentHeight - list.height > before + 1, "the content has grown")
        compare(list.contentY, before)
    }

    function test_a_refused_note_tells_why_in_sight() {
        dayWith(takes)
        longTake()
        Shell.templates = ({ "ui.refused": "Das Mikrofon ist nicht erlaubt. Erlaube es in den Einstellungen des Telefons, dann geht es." })
        Capture.starting = true
        start(resume(0))

        mouseClick(button("ui.home.note"))
        tryVerify(() => Capture.calls.includes("startVoice:vfx:t2"), 2000)
        wait(700)
        Capture.failed("ui.refused")
        wait(100)

        verify(inSight(findChild(win.pages.items["vfx/StartPage"], "mediaNote")))
    }

    // Review of #220: the fields stayed scrolled to their end, below all media of the take.
    function test_a_note_from_the_start_page_is_in_sight_above_many_media() {
        dayWith(takes)
        longTake()
        const view = JSON.parse(Vfx.takeViewJson)
        view.media = Array.from({ length: 17 }, (_, i) => ({ id: "m" + i, kind: "voice", file: "/m", time_text: "10:" + (10 + i) }))
        Vfx.takeViewJson = JSON.stringify(view)
        start(resume(0))

        mouseClick(button("ui.home.note"))
        tryVerify(() => Capture.recording, 2000)
        wait(700)
        const page = win.pages.items["vfx/StartPage"]
        verify(inSight(findChild(page, "stopButton")), "the button that ends it")

        Capture.recording = false
        Capture.failed("ui.error.mic_denied")
        wait(100)
        verify(inSight(findChild(page, "mediaNote")), "why it failed")
    }

    // "Export" lies where "Notiz" was: a double tap must not open it, which would end the note.
    function test_a_double_tap_does_not_hit_the_tabs() {
        dayWith(takes)
        start(resume(0))
        const note = button("ui.home.note")
        const at = note.mapToItem(win.contentItem, note.width / 2, note.height / 2)

        mouseClick(win.contentItem, at.x, at.y)
        wait(120)
        mouseClick(win.contentItem, at.x, at.y)
        wait(100)

        const page = win.pages.items["vfx/StartPage"]
        compare(page.tab, 0)
        verify(Capture.recording, "the note runs on")
        wait(600)
        mouseClick(win.contentItem, at.x, at.y)
        tryCompare(page, "tab", 3, 2000, "a tab opens as before")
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
        verify(findChild(win.pageStack.currentItem, "takePane").sheetOpen, "the sheet of the first take")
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
        compare(findChild(home, "moduleTile").hint, "ui.home.no_day", "the tile opens the project's days")
    }

    // Review of #213: a full phone was told its sound documents were unreadable.
    function test_documents_not_moved_yet_are_not_called_unreadable() {
        Shell.homeUnmoved = ["project-1"]
        start(null)

        const notice = findChild(home, "homeNotice")
        verify(notice)
        compare(notice.modelData.text, "ui.home.unmoved")
        verify(notice.visible && notice.height > 0)
        Shell.homeUnmoved = []
    }
}
