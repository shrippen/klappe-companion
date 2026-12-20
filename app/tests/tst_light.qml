import QtQuick
import QtTest
import QtQuick.Controls
import Companion.Bridge
import Companion.Platform
import Kante

// The light module: opened without a project, the meter from the first frame to the kept
// measurement, the grey card, and what it says when something fails.
LightCase {
    name: "Light"
    when: windowShown

    function relocks() {
        return FixedCamera.calls.filter(c => c === "relock").length
    }

    // The camera's check answers `json`; true if the camera is set anew for it.
    function checked(json) {
        const before = relocks()
        Light.responseJson = JSON.stringify(json)
        FixedCamera.response("{}", "{}")
        wait(50)
        return relocks() > before
    }

    function test_opens_without_a_project() {
        compare(win.pageStack.get(0).empty, true)
        openHome()
        verify(win.pageStack.currentItem.view.checks.length === 1)
    }

    // Owner, 15.12.2026: the camera comes first; the list of what was kept is behind it, and both
    // ways back from there lead to the camera.
    function test_the_tile_opens_the_camera_and_the_list_goes_back_to_it() {
        openCamera()
        compare(win.pageStack.depth, 2)
        compare(FixedCamera.calls.join(), "open")
        for (const back of [() => win.pageStack.currentItem.back(), () => win.pageStack.goBack()]) {
            FixedCamera.calls = []
            find("keptButton").clicked()
            tryVerify(() => win.pageStack.currentItem === win.pages.items["licht/ListPage"], 2000)
            compare(win.pageStack.depth, 2, "in place of the camera")
            compare(FixedCamera.calls.join(), "close", "no camera behind a list")
            back()
            tryCompare(win.pageStack.currentItem, "objectName", "measurePage", 2000)
            compare(win.pageStack.depth, 2)
            compare(FixedCamera.calls.join(), "close,open")
            wait(700)
        }
        find("backButton").clicked()
        tryCompare(win.pageStack, "depth", 1, 2000)
    }

    // Kept for the whole run, it must open as if it were new.
    function test_the_camera_page_starts_anew() {
        measuring()
        find("cardButton").clicked()
        win.pageStack.currentItem.tell("! x", true)
        find("backButton").clicked()
        tryCompare(win.pageStack, "depth", 1, 2000)
        FixedCamera.frame("late")
        wait(700)
        openCamera()
        const page = win.pageStack.currentItem
        compare([page.carding, page.answer, page.frame, page.view, page.busy].join(), "false,,,,false")
    }

    function test_the_meter_measures_and_keeps() {
        openMeter()
        compare(FixedCamera.calls.join(), "open")
        verify(find("meterNote").visible, "the exposure is being set")
        verify(!find("shutter").enabled)

        FixedCamera.locked = true
        FixedCamera.response("{}", "{}")
        Light.measureJson = measured(["Links 0,9 Blenden zu dunkel"])
        FixedCamera.frame("f1")
        verify(!find("meterNote").visible)
        verify(find("wallColor").visible)
        compare(find("wallColor").tolerance, 1 / 3)
        compare(texts("wallNote").join(), "! Links 0,9 Blenden zu dunkel")

        // The photo beside the wall's colours, with the numbers it says (owner, 15.12.2026).
        Platform.still = "still-1.jpg"
        find("shutter").clicked()
        const card = findChild(win, "stillCard")
        verify(card, "the card is made")
        compare(findChild(card, "stillTitle").text, "84 %")
        // "in ±⅓ Blende": the mono font has no third, the Pixel 4 drew a box in the kept picture.
        compare(findChild(card, "stillSub").font.family, KanteStyle.defaultFont.family)
        verify(findChild(card, "keptPlain").visible)
        verify(findChild(findChild(card, "keptSeen"), "wallColor").visible)
        Light.measureJson = measured([])
        FixedCamera.frame("f2")
        compare(texts("wallNote").join(), "! Links 0,9 Blenden zu dunkel", "the numbers stand still meanwhile")
        tryVerify(() => Light.calls.join() === "keep:still-1.jpg", 3000)
        verify(find("meterAnswer").visible)
        tryVerify(() => findChild(win, "stillCard") === null, 2000, "the card is gone")
    }

    // Owner, 15.12.2026: the exposure can be set by hand, on the same wheel. A greenscreen is
    // measured at the exposure the camera found.
    function test_the_exposure_is_set_on_the_wheel() {
        openCamera()
        FixedCamera.locked = true
        const page = win.pageStack.currentItem
        if (page.greenscreen) {
            find("greenButton").clicked()
        }
        const view = page.viewId
        find("exposureSwitch").clicked()
        const wheel = find("wheel")
        compare(wheel.names.length, 19)
        compare(wheel.currentIndex, 9)
        compare(find("exposureHold"), null, "it always stands still here")
        wheel.turnTo(7)
        fuzzyCompare(FixedCamera.exposure, -2 / 3, 0.001)
        compare(page.viewId, view, "the view stays")

        // Review of #201: the wall was measured in the picture still made by hand.
        FixedCamera.frame("by hand")
        find("greenButton").clicked()
        compare(page.frame, "")
        compare(page.view, null)
        compare(FixedCamera.exposure, 0)
        compare(find("exposureSwitch"), null)
        verify(wheel.names.length < 19, "the wheel has the views again")
        find("greenButton").clicked()
        fuzzyCompare(FixedCamera.exposure, -2 / 3, 0.001)

        find("exposureSwitch").clicked()
        find("exposureZero").clicked()
        compare(FixedCamera.exposure, 0)
        find("exposureSwitch").clicked()
        compare(wheel.names.length < 19, true)
    }

    // Left right after the shutter, the camera runs until the picture is drawn: it was kept black
    // (review of #186).
    function test_left_at_once_the_camera_waits_for_the_picture() {
        Platform.still = "still-1.jpg"
        for (const leave of [() => find("backButton").clicked(), () => find("keptButton").clicked(), () => win.pageStack.goBack()]) {
            Light.lookValue = Object.assign({}, Light.lookValue, { greenscreen: false })
            measuring()
            Platform.kept = null
            Light.calls = []
            find("shutter").clicked()
            leave()
            verify(Platform.kept !== null || !FixedCamera.calls.includes("close"), "closed before the picture was drawn")
            tryVerify(() => FixedCamera.calls.includes("close"), 3000)
            verify(Platform.kept !== null, "drawn before the camera closed")
            compare(Light.calls.filter(c => c.startsWith("picture")).join(), "picture:still-1.jpg")
            while (win.pageStack.depth > 1) {
                win.pageStack.pop()
            }
            wait(700)
            FixedCamera.calls = []
        }
    }

    // Not written, or not kept: who was leaving stays and reads it (review of #187).
    function test_left_at_once_a_lost_picture_is_told() {
        Light.lookValue = Object.assign({}, Light.lookValue, { greenscreen: false })
        measuring()
        for (const lost of [{ still: "", key: "" }, { still: "still-1.jpg", key: "ui.error.io" }]) {
            Platform.still = lost.still
            Light.failKey = lost.key
            Platform.kept = null
            find("shutter").clicked()
            find("backButton").clicked()
            tryVerify(() => Platform.kept !== null, 3000)
            wait(300)
            verify(find("meterAnswer")?.text.startsWith("!"), "told on the page that stays: " + JSON.stringify(lost))
        }
        Platform.still = "still-1.jpg"
        Light.failKey = ""
        find("backButton").clicked()
        tryCompare(win.pageStack, "depth", 1, 2000)
    }

    // The word of the picture before it must not take the failure along (review of #188).
    function test_a_failure_outlasts_the_word_before() {
        Light.lookValue = Object.assign({}, Light.lookValue, { greenscreen: false })
        measuring()
        find("shutter").clicked()
        tryVerify(() => find("meterAnswer")?.text.startsWith("✓"), 3000)
        Platform.still = ""
        find("shutter").clicked()
        tryVerify(() => find("meterAnswer")?.text.startsWith("!"), 3000)
        wait(2300)
        verify(find("meterAnswer")?.text.startsWith("!"), "still told")
        Platform.still = "still-1.jpg"
    }

    // Owner, 15.12.2026: all that can be set, in one place, from the gear; back by the button and by
    // the system leads to the camera.
    function test_all_settings_go_back_to_the_camera() {
        openMeter()
        win.width = 829
        win.height = 392
        for (const back of [() => win.pageStack.currentItem.back(), () => win.pageStack.goBack()]) {
            find("gearButton").clicked()
            tryVerify(() => findChild(win, "viewSheet")?.opened === true, 2000)
            findChild(findChild(win, "viewSheet").contentItem, "allSettings").clicked()
            tryVerify(() => win.pageStack.currentItem.section === "light", 2000)
            compare(win.pageStack.depth, 2, "in place of the camera")
            verify(FixedCamera.calls.includes("close"), "the camera stops")
            const page = win.pageStack.currentItem
            wait(700)
            compare(Platform.turning, Platform.Turning.Free, "the phone stays on its side")
            verify(page.width >= win.width, "the whole window: " + page.width)
            tryVerify(() => findChild(page, "choice_red") !== null, 3000)
            findChild(page, "mode_monitor").clicked()
            findChild(page, "choice_red").clicked()
            compare(Light.lookValue.false_template, "red")
            findChild(page, "framePreset").clicked()
            compare(Light.lookValue.false_template, "red", "one choice keeps the others")
            back()
            tryCompare(win.pageStack.currentItem, "objectName", "measurePage", 2000)
            compare(win.pageStack.currentItem.look.false_template, "red")
            wait(700)
        }
    }

    // Review of #191: left at once by the sheet, the camera waits for its picture as with "‹".
    function test_all_settings_wait_for_the_picture() {
        openMeter()
        find("gearButton").clicked()
        tryVerify(() => findChild(win, "viewSheet")?.opened === true, 2000)
        const meter = win.pageStack.currentItem
        meter.busy = true
        findChild(findChild(win, "viewSheet").contentItem, "allSettings").clicked()
        compare(win.pageStack.currentItem, meter)

        meter.busy = false
        tryVerify(() => win.pageStack.currentItem.section === "light", 2000)
    }

    // Owner, 15.12.2026: the checks come once in a setup, after a wall is kept.
    function test_the_checks_are_asked_at_the_first_wall() {
        const sheet = () => findChild(win, "checkSheet")
        const keep = () => {
            const before = Light.calls.length
            find("shutter").clicked()
            tryVerify(() => Light.calls.length > before, 3000)
        }
        Light.homeJson = home({ asks: true })
        measuring()
        keep()
        // Tapped while the sheet is still growing in.
        tryVerify(() => sheet()?.visible === true, 2000)
        verify(!sheet().opened)
        verify(Light.calls.includes("asked"))
        const check = findChild(sheet().contentItem, "lightCheck")
        Light.homeJson = home({ asks: false, checks: [{ id: "folds", name: "Stoff ohne Falten", done: true }] })
        check.clicked()
        compare(Light.calls[Light.calls.length - 1], "keptCheck:folds", "for the wall just kept too")
        tryVerify(() => findChild(sheet().contentItem, "lightCheck")?.modelData.done === true, 2000)
        findChild(sheet().contentItem, "checksDone").clicked()
        tryVerify(() => !sheet().visible, 2000)

        keep()
        wait(300)
        verify(!sheet().visible, "not at the second")
        Light.homeJson = home({ asks: true })
        win.pageStack.currentItem.change("greenscreen", false)
        keep()
        wait(300)
        verify(!sheet().visible, "not for a plain picture")
    }

    // Who leaves right after the shutter is asked at the next wall; who has to stay is asked now.
    function test_who_leaves_is_not_asked_for_the_checks() {
        Light.homeJson = home({ asks: true })
        measuring()
        find("shutter").clicked()
        find("backButton").clicked()
        tryCompare(win.pageStack, "depth", 1, 3000)
        wait(700)
        verify(!Light.calls.includes("asked"))

        measuring()
        Platform.still = ""
        find("shutter").clicked()
        find("backButton").clicked()
        tryVerify(() => findChild(win, "checkSheet")?.visible === true, 3000)
        Platform.still = "still-1.jpg"
    }

    // A full phone: the wall's numbers are kept, the picture is told lost.
    function test_the_wall_is_kept_without_its_picture() {
        Light.measureJson = measured([])
        measuring()
        Platform.still = ""
        find("shutter").clicked()
        tryVerify(() => Light.calls.join() === "keep:", 3000)
        verify(find("meterAnswer").text.startsWith("!"), find("meterAnswer").text)
        Platform.still = "still-1.jpg"
    }

    // The camera was lost (asleep, or another app): the page asks for it again without being left.
    function test_a_lost_camera_can_be_asked_again() {
        openMeter()
        FixedCamera.error = "ui.error.camera_failed"
        tryVerify(() => find("relockButton").enabled, 2000, "a lost camera can be asked for again")
        find("relockButton").clicked()
        compare(FixedCamera.calls.join(), "open,relock")
    }

    function test_a_kept_picture_opens() {
        Light.measurements = { p1: JSON.stringify({ id: "p1", name: "Bild 1", time_text: "14:20", said: "Falschfarbe · ARRI", picture: null }) }
        Light.homeJson = home({ items: [{ id: "p1", kind: "picture", name: "Bild 1", time_text: "14:20", said: "Falschfarbe · ARRI", tier: "good" }] })
        openHome()
        find("lightItem").clicked()
        tryCompare(win.pageStack.currentItem, "title", "Bild 1", 2000)
        compare(find("pictureSaid").text, "Falschfarbe · ARRI")
    }

    // What went wrong is told there too.
    function test_the_monitor_tells_a_failure() {
        Light.lookValue = Object.assign(Light.lookValue, { greenscreen: false })
        measuring()
        compare(visibleNamed("wallLine").length, 0)
        Light.failed("ui.error.save")
        compare(visibleNamed("meterAnswer").length, 1)
    }

    // All warnings on a tap, and back.
    function test_a_tap_shows_every_warning() {
        Light.measureJson = measured(["Links 0,9 Blenden zu dunkel", "Rechts 0,5 Blenden zu hell"])
        measuring()
        compare(texts("wallNote").join(), "! Links 0,9 Blenden zu dunkel (+1)")
        // The page has slid in.
        tryVerify(() => find("cameraFrame").mapToItem(null, 0, 0).x === 0, 2000)
        mouseClick(find("wallLine"))
        tryVerify(() => texts("wallNote").length === 2, 1000)
        mouseClick(find("wallLine"))
        tryVerify(() => texts("wallNote").length === 1, 1000)
    }

    // Only the meter turns with the phone; leaving it holds the app upright again.
    function test_only_the_meter_turns() {
        openMeter()
        compare(Platform.turning, Platform.Turning.Free)
        win.pageStack.pop()
        tryCompare(Platform, "turning", Platform.Turning.Upright, 2000)
    }

    function test_the_wall_is_measured_only_for_the_greenscreen() {
        openMeter()
        verify(FixedCamera.measuring)
        Light.lookValue = Object.assign({}, Light.lookValue, { greenscreen: false })
        findChild(win, "measurePage").readLook()
        verify(!FixedCamera.measuring, "the monitor shows no wall")
    }

    // The monitor gets no frames: the last one is of the wall seen before it.
    function test_the_greenscreen_waits_for_a_new_frame() {
        openMeter()
        const page = findChild(win, "measurePage")
        FixedCamera.locked = true
        FixedCamera.frame("wall A")
        verify(page.view !== null)

        page.turnGreen(false)
        page.turnGreen(true)
        compare(page.frame, "")
        compare(page.view, null, "nothing to keep of the wall before")

        FixedCamera.frame("wall B")
        verify(page.view !== null)
    }

    function test_the_card_takes_the_last_frame() {
        openMeter()
        FixedCamera.locked = true
        FixedCamera.frame("f1")
        find("cardButton").clicked()
        verify(find("cardFrame").visible && !find("wallColor").visible)
        FixedCamera.frame("f2")

        Light.failKey = "ui.error.card_uneven"
        find("shutter").clicked()
        verify(find("cardFrame").visible, "the card is still to be measured")
        compare(find("meterAnswer").text, "! " + Texts.t("ui.error.card_uneven"))
        tryVerify(() => win.errorSeen, 1000, "told on the page, not in the window's bar")

        Light.failKey = ""
        find("shutter").clicked()
        verify(!find("cardFrame").visible)
        compare(Light.calls.join(), "card:f2,card:f2")
    }

    // Light or phone that move during the check spoil it, and it may look like a curve then.
    function test_a_failed_check_is_tried_again() {
        openMeter()
        verify(checked({ usable: false, note: "unsicher" }), "first")
        verify(checked({ usable: true, note: "Kurve" }), "second")
        verify(!checked({ usable: false, note: "unsicher" }), "then it is said")
        FixedCamera.locked = true
        FixedCamera.frame("f1")
        compare(texts("wallNote").join(), "! unsicher")
    }

    function test_a_good_check_gives_new_tries() {
        openMeter()
        verify(checked({ usable: false, note: "unsicher" }))
        verify(checked({ usable: false, note: "unsicher" }))
        verify(!checked({ usable: true, note: "" }))
        // The phone was off and on: the camera sets itself anew.
        verify(checked({ usable: false, note: "unsicher" }), "after a good one")
    }

    function test_in_the_dark_it_is_not_tried_again() {
        openMeter()
        Light.measureJson = "null"
        verify(!checked({ usable: false, note: "unsicher" }))
    }

    function test_no_light_and_no_camera_are_named() {
        openMeter()
        FixedCamera.locked = true
        Light.measureJson = "null"
        FixedCamera.frame("f1")
        compare(find("meterNote").text, Texts.t("ui.light.no_light"))
        verify(!find("shutter").enabled)
        FixedCamera.error = "ui.error.camera_fixed"
        compare(find("meterNote").text, Texts.t("ui.error.camera_fixed"))
    }

    // NF-04: 48 dp at least.
    function test_the_meter_is_easy_to_hit() {
        openMeter()
        for (const name of ["backButton", "wheel", "fillButton", "gearButton", "shutter", "cardButton", "relockButton", "legendSwitch"]) {
            verify(find(name).height >= KanteStyle.unit(48), name + ": " + find(name).height)
        }
        const menu = openSheet()
        for (const [tab, names] of [[0, ["mode_monitor", "sheetClose"]], [1, ["choice_arri"]], [2, ["framePreset", "frameTake"]]]) {
            findChild(menu, "sheetTabs").activated(tab)
            waitForRendering(win.contentItem)
            for (const name of names) {
                verify(findChild(menu, name).height >= KanteStyle.unit(48), name)
            }
        }
    }

    function test_leaving_closes_the_camera() {
        openMeter()
        win.pageStack.pop()
        tryVerify(() => FixedCamera.calls.includes("close"), 2000)
    }

    // On the Pixel 4 on its side the system's back put Licht's first page beside the meter, its
    // camera still running (15.12.2026).
    function test_the_systems_back_leaves_the_meter_data() {
        return sizes()
    }

    function test_the_systems_back_leaves_the_meter(data) {
        hold(data)
        win.pageStack.goBack()
        tryVerify(() => FixedCamera.calls.includes("close"), 2000)
        tryCompare(win.pageStack, "depth", 1, 2000)
        compare(Platform.turning, Platform.Turning.Upright)
    }

    // The page left is put away later: it must not close the camera it opened anew.
    function test_reopened_at_once_the_camera_stays_open() {
        for (const pause of [0, 50, 300]) {
            FixedCamera.calls = []
            openMeter()
            win.pageStack.pop()
            wait(pause)
            win.showModule(win.modules.find(m => m.homePage === "licht/MeasurePage"))
            wait(1000)
            compare(FixedCamera.calls.join(), "open,close,open", "after " + pause + " ms")
            win.pageStack.pop(win.pageStack.get(0))
            wait(800)
        }
    }

    function test_the_distance_is_kept_once_typed() {
        openHome()
        const field = find("distanceField")
        field.forceActiveFocus()
        field.text = "2,4"
        field.textEdited()
        tryCompare(Light, "calls", ["distance:2,4"], 2000)
        field.focus = false
        compare(Light.calls.length, 1, "leaving the field saves nothing twice")
    }

    function test_a_kept_measurement_opens_and_goes() {
        Light.homeJson = home({ items: [{ id: "m1", kind: "wall", name: "Setup 1", time_text: "14:20", said: "84 %", tier: "check" }] })
        const view = JSON.parse(measured([]))
        Light.measurements = { m1: JSON.stringify(Object.assign(view, { id: "m1", name: "Setup 1", time_text: "14:20", key_note: "", unsure_note: "",
            distance: "2,4 m", distance_tier: "good", checks: [], picture: null })) }
        openHome()
        find("lightItem").clicked()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["licht/MeasurementPage"], 2000)
        compare(win.pageStack.currentItem.title, "Setup 1")
        compare(find("wallColor").values.length, 768)
        compare(find("wallColor").tolerance, 1 / 3)
        verify(find("wallColor").visible)

        // Its picture has the colours in it: shown as it is, nothing laid over it.
        const pair = Object.assign(JSON.parse(Light.measurements.m1), { picture: "/m1.jpg" })
        Light.measurements = { m1: JSON.stringify(pair) }
        Light.changed()
        tryVerify(() => find("keptPair").visible, 2000)
        verify(!find("wallColor").visible)
    }
    // On the Pixel 4 the picture showed above and below an opaque waveform (15.12.2026).
    function test_the_waveform_hides_its_picture_unless_seen_through() {
        const comp = Qt.createComponent("../qml/licht/AnalysisView.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const stand = createTemporaryQmlObject("import QtQuick; Rectangle { width: 64; height: 48 }", win.contentItem)
        const wave = createTemporaryObject(comp, win.contentItem, { viewId: "wave", video: stand, width: 400, height: 200 })
        verify(!findChild(wave, "livePicture").visible)
        wave.look = { wave_opacity: 0.5 }
        verify(findChild(wave, "livePicture").visible)
    }
}
