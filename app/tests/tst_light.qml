import QtQuick
import QtTest
import QtQuick.Controls
import Companion.Bridge
import Companion.Platform
import Kante

// The light module: opened without a project, the meter from the first frame to the kept
// measurement, the grey card, and what it says when something fails.
TestCase {
    name: "Light"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function measured(notes) {
        return JSON.stringify({ stops: Array(768).fill(0.1), columns: 32, tolerance: 1 / 3, profile: Array(32).fill({ low: -0.4, mid: 0, high: 0.3 }),
            even: "84 %", even_tier: "check", low: "−0,9", high: "+0,4", key: "−0,7", key_tier: "good", notes: notes })
    }

    function home(extra) {
        return JSON.stringify(Object.assign({ distance: "", distance_note: "", card: "", done: 0, items: [],
            checks: [{ id: "folds", name: "Stoff ohne Falten", done: false }] }, extra))
    }

    function init() {
        Shell.homeProjects = []
        Light.calls = []
        Light.failKey = ""
        Light.homeJson = home({})
        Light.measureJson = measured([])
        Light.responseJson = JSON.stringify({ usable: true, note: "" })
        FixedCamera.calls = []
        FixedCamera.locked = false
        FixedCamera.error = ""
        FixedCamera.available = true
        Light.lookValue = { frame_on: true, frame_ratio: 2.39, legend: true, wave_opacity: 1, top_view: "false_color",
            bottom_view: "wave", focus: null, false_template: "wall", wave_mode: "wall", scope_gain: false,
            scope_bright: false, scope_skin: true, scope_targets: true, mono: "luma" }
        Light.bandsValue = []
        Light.lutsValue = []
        Light.chainValue = null
        FixedCamera.traces = ({})
        Capture.calls = []
        Capture.canCapture = true
        Capture.zoom = 1
        Capture.zoomMin = 1
        Capture.zoomMax = 1
        Light.looks = 0
        win = null
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.settled, 45000)
    }

    function cleanup() {
        if (!win) {
            return
        }
        while (win.pageStack.depth > 1) {
            win.pageStack.pop()
        }
    }

    function find(name) {
        return findChild(win.pageStack.currentItem, name)
    }

    function openHome() {
        mouseClick(findChild(win.pageStack.get(0), "toolTile"))
        tryVerify(() => win.pageStack.currentItem === win.pages.items["licht/HomePage"], 2000)
    }

    function openMeter() {
        openHome()
        win.pageStack.currentItem.measure()
        tryCompare(win.pageStack.currentItem, "objectName", "measurePage", 2000)
        waitForRendering(win.contentItem)
    }

    function texts(name) {
        const found = []
        const walk = item => {
            for (const child of item.children) {
                if (child.objectName === name) {
                    found.push(child.text)
                }
                walk(child)
            }
        }
        walk(win.pageStack.currentItem)
        return found
    }

    function test_opens_without_a_project() {
        compare(win.pageStack.get(0).empty, true)
        openHome()
        verify(win.pageStack.currentItem.view.checks.length === 1)
    }

    function test_the_meter_measures_and_keeps() {
        openMeter()
        compare(FixedCamera.calls.join(), "open")
        verify(find("meterNote").visible, "the exposure is being set")
        verify(!find("keepButton").enabled)

        FixedCamera.locked = true
        FixedCamera.response("{}", "{}")
        Light.measureJson = measured(["Links 0,9 Blenden zu dunkel"])
        FixedCamera.frame("f1")
        verify(!find("meterNote").visible)
        verify(find("wallColor").visible)
        compare(find("wallColor").tolerance, 1 / 3)
        compare(texts("wallNote").join(), "! Links 0,9 Blenden zu dunkel")

        find("keepButton").clicked()
        compare(Light.calls.join(), "keep:wall-1.jpg")
        verify(find("meterAnswer").visible)
    }

    // The camera was lost (asleep, or another app): the page asks for it again without being left.
    function test_a_lost_camera_can_be_asked_again() {
        openMeter()
        FixedCamera.error = "ui.error.camera_failed"
        tryVerify(() => find("relockButton").enabled, 2000, "a lost camera can be asked for again")
        find("relockButton").clicked()
        compare(FixedCamera.calls.join(), "open,relock")
    }

    function measuring() {
        openMeter()
        FixedCamera.locked = true
        FixedCamera.frame("f1")
    }

    function visibleNamed(name) {
        const found = []
        const walk = item => {
            for (const child of item.children) {
                if (child.objectName === name && child.visible) {
                    found.push(child)
                }
                walk(child)
            }
        }
        walk(win.pageStack.currentItem)
        return found
    }

    // Upright (owner, 14.12.2026): the picture's views above, the waveform and vectorscope below;
    // each area swiped.
    function test_upright_shows_two_areas() {
        measuring()
        verify(find("uprightMeter"))
        compare(visibleNamed("wallColor").length, 1)
        compare(visibleNamed("wallWave").length, 1)
        compare(find("wallWave").bandTo, 1 / 3)
        compare(find("wallWave").bandFrom, -1 / 3)
        find("bottomDots").activated(1)
        compare(Light.lookValue.bottom_view, "scope")

        find("topDots").activated(1)
        compare(Light.lookValue.top_view, "picture")
        tryCompare(find("topStrip"), "currentIndex", 1, 2000)
        tryVerify(() => visibleNamed("frameGuide").length === 1, 2000)
        compare(visibleNamed("frameGuide")[0].ratio, 2.39)
    }

    // On its side: all views; a tap opens one as large as the screen, "Alle" goes back.
    function test_lying_opens_one_view_and_all_again() {
        win.width = 800
        win.height = 420
        measuring()
        tryVerify(() => find("lyingMeter"), 2000)
        compare(visibleNamed("tile").length, 5)

        mouseClick(visibleNamed("tile")[1])
        compare(Light.lookValue.focus, "picture")
        tryVerify(() => find("focusedView"), 2000)
        compare(find("focusedView").viewId, "picture")

        mouseClick(find("allViews"))
        compare(Light.lookValue.focus, null)
        tryCompare(visibleNamed("tile"), "length", 5, 2000)
    }

    // The quick switches save the look at once; the menu takes a frame typed as width and height.
    function test_switches_and_frame_are_kept() {
        Light.lookValue = Object.assign(Light.lookValue, { top_view: "picture" })
        measuring()
        const legendless = Light.looks
        find("frameSwitch").clicked()
        compare(Light.lookValue.frame_on, false)
        verify(Light.looks > legendless)
        compare(visibleNamed("frameGuide")[0].ratio, 0)

        find("viewMenu").clicked()
        const menu = win.Overlay.overlay
        tryVerify(() => findChild(menu, "frameWidth"), 2000)
        findChild(menu, "frameWidth").text = "1920"
        findChild(menu, "frameHeight").text = "1080"
        findChild(menu, "frameTake").clicked()
        fuzzyCompare(Light.lookValue.frame_ratio, 16 / 9, 0.001)
        compare(Light.lookValue.frame_on, true)
    }

    // Only the meter turns with the phone; leaving it holds the app upright again.
    function test_only_the_meter_turns() {
        openMeter()
        compare(Platform.turning, Platform.Turning.Free)
        win.pageStack.pop()
        tryCompare(Platform, "turning", Platform.Turning.Upright, 2000)
    }

    function test_the_card_takes_the_last_frame() {
        openMeter()
        FixedCamera.locked = true
        FixedCamera.frame("f1")
        find("cardButton").clicked()
        verify(find("cardFrame").visible && !find("wallColor").visible)
        FixedCamera.frame("f2")

        Light.failKey = "ui.error.card_uneven"
        find("keepButton").clicked()
        verify(find("cardFrame").visible, "the card is still to be measured")
        compare(find("meterAnswer").text, "! " + Texts.t("ui.error.card_uneven"))
        tryVerify(() => win.errorSeen, 1000, "told on the page, not in the window's bar")

        Light.failKey = ""
        find("keepButton").clicked()
        verify(!find("cardFrame").visible)
        compare(Light.calls.join(), "card:f2,card:f2")
    }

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
        verify(!find("keepButton").enabled)
        FixedCamera.error = "ui.error.camera_fixed"
        compare(find("meterNote").text, Texts.t("ui.error.camera_fixed"))
    }

    // On the Pixel 4 "Graukarte" and "Neu einstellen" were cut side by side: in its larger type the
    // longer one takes 160 units.
    function test_the_buttons_have_room_for_their_words_data() {
        return [{ tag: "upright", width: 392, height: 829 }, { tag: "lying", width: 829, height: 392 }]
    }

    function test_the_buttons_have_room_for_their_words(data) {
        win.width = data.width
        win.height = data.height
        openMeter()
        for (const name of ["cardButton", "relockButton", "keepButton"]) {
            verify(find(name).width >= KanteStyle.unit(160), name + ": " + find(name).width)
        }
    }

    // NF-04: 48 dp at least.
    function test_the_meter_is_easy_to_hit() {
        openMeter()
        for (const name of ["cardButton", "relockButton", "keepButton", "legendSwitch"]) {
            verify(find(name).height >= KanteStyle.unit(48), name + ": " + find(name).height)
        }
        verify(find("topDots").touchSize >= KanteStyle.unit(48), "dots: " + find("topDots").touchSize)
        find("topDots").activated(1)
        tryVerify(() => find("frameSwitch"), 2000)
        for (const name of ["frameSwitch", "viewMenu"]) {
            verify(find(name).height >= KanteStyle.unit(48), name + ": " + find(name).height)
        }
        find("viewMenu").clicked()
        tryVerify(() => findChild(win.Overlay.overlay, "frameTake"), 2000)
        for (const name of ["framePreset", "frameTake"]) {
            verify(findChild(win.Overlay.overlay, name).height >= KanteStyle.unit(48), name)
        }
    }

    function test_leaving_closes_the_camera() {
        openMeter()
        win.pageStack.pop()
        tryVerify(() => FixedCamera.calls.includes("close"), 2000)
    }

    // The page left is destroyed later: it must not close the camera its successor opened.
    function test_reopened_at_once_the_camera_stays_open() {
        for (const pause of [0, 50, 300]) {
            FixedCamera.calls = []
            openMeter()
            win.pageStack.pop()
            wait(pause)
            win.pageStack.currentItem.measure()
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
        Light.homeJson = home({ items: [{ id: "m1", name: "Setup 1", time_text: "14:20", even: "84 %", tier: "check" }] })
        const view = JSON.parse(measured([]))
        Light.measurements = { m1: JSON.stringify(Object.assign(view, { id: "m1", name: "Setup 1", time_text: "14:20", key_note: "", unsure_note: "",
            distance: "2,4 m", distance_tier: "good", checks: [], picture: null })) }
        openHome()
        find("lightItem").clicked()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["licht/MeasurementPage"], 2000)
        compare(win.pageStack.currentItem.title, "Setup 1")
        compare(find("wallColor").values.length, 768)
        compare(find("wallColor").tolerance, 1 / 3)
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

    // On the Pixel 4 on its side the frame menu ran off the screen: the free ratio was cut.
    function test_the_frame_menu_fits_a_phone_on_its_side() {
        // The Pixel 4 on its side, below the status bar: 829 × 338 dp.
        win.width = 829
        win.height = 338
        Light.lookValue = Object.assign(Light.lookValue, { focus: "picture" })
        measuring()
        tryVerify(() => find("viewMenu"), 2000)
        find("viewMenu").clicked()
        const menu = win.Overlay.overlay
        tryVerify(() => findChild(menu, "frameTake"), 2000)
        const take = findChild(menu, "frameTake")
        tryVerify(() => take.mapToItem(win.contentItem, 0, take.height).y <= win.height, 2000, "the free ratio is on the screen")
    }
    // A maker's scale colours every pixel, with its bands as the legend.
    function test_a_maker_scale_colours_per_pixel() {
        measuring()
        find("viewMenu").clicked()
        const menu = win.Overlay.overlay
        tryVerify(() => findChild(menu, "choice_arri"), 2000)
        Light.bandsValue = [{ from: 0.38, to: 0.42, color: "green" }]
        findChild(menu, "choice_arri").clicked()
        compare(Light.lookValue.false_template, "arri")
        tryVerify(() => visibleNamed("legend").length === 1, 2000)
        const legend = visibleNamed("legend")[0]
        compare(legend.entries.length, 1)
        compare(legend.entries[0].text, "38–42 %")
        verify(!find("wallColor"), "the wall's own grid is gone")
    }

    // The waveform's mode comes from its menu; the camera draws only what is shown.
    function test_the_camera_draws_only_shown_traces() {
        measuring()
        compare(FixedCamera.traces.wave ?? "", "", "the wall's own waveform needs no traces")
        verify(!FixedCamera.traces.scope)

        Light.lookValue = Object.assign(Light.lookValue, { bottom_view: "scope" })
        cleanup()
        measuring()
        verify(FixedCamera.traces.scope)
        compare(FixedCamera.traces.turn % 180, 90, "upright the waveform follows the turned picture")
        tryVerify(() => visibleNamed("vectorscope").length === 1, 2000)
        find("gainSwitch").clicked()
        compare(Light.lookValue.scope_gain, true)
        compare(FixedCamera.traces.gain, 2)
        compare(visibleNamed("vectorscope")[0].gain, 2)
        find("targetSwitch").clicked()
        compare(visibleNamed("vectorscope")[0].barsShown, false)
    }

    function test_the_wave_menu_draws_a_parade() {
        win.width = 800
        win.height = 420
        Light.lookValue = Object.assign(Light.lookValue, { focus: "wave" })
        measuring()
        tryVerify(() => find("viewMenu"), 2000)
        find("viewMenu").clicked()
        const menu = win.Overlay.overlay
        tryVerify(() => findChild(menu, "choice_parade"), 2000)
        findChild(menu, "choice_parade").clicked()
        compare(Light.lookValue.wave_mode, "parade")
        compare(FixedCamera.traces.wave, "parade")
        tryVerify(() => visibleNamed("pixelWave").length === 1, 2000)
        compare(visibleNamed("pixelWave")[0].panes.join(), "ui.light.mono.red,ui.light.mono.green,ui.light.mono.blue", "the panes are named from the catalogue")
        compare(FixedCamera.traces.turn % 180, 0, "on its side the waveform follows the sensor")
    }

    function test_mono_takes_one_channel() {
        Light.lookValue = Object.assign(Light.lookValue, { top_view: "mono" })
        measuring()
        find("mono_red").clicked()
        compare(Light.lookValue.mono, "red")
        verify(find("mono_red").checked)
    }
    // On the Pixel 4 the legend covered the false colour's tile and the vectorscope named itself twice.
    function test_tiles_show_no_legend_and_one_name() {
        win.width = 800
        win.height = 420
        Light.lookValue = Object.assign(Light.lookValue, { false_template: "arri" })
        Light.bandsValue = [{ from: 0.38, to: 0.42, color: "green" }]
        measuring()
        tryVerify(() => find("lyingMeter"), 2000)
        compare(visibleNamed("legend").length, 0)
        tryVerify(() => visibleNamed("vectorscope").length === 1, 2000)
        compare(visibleNamed("vectorscope")[0].title, "")
    }
    // The look LUTs: loaded on Licht's first page, switched on the picture view.
    function test_a_lut_is_chosen_and_switched() {
        Light.lutsValue = [{ id: "a", name: "Show", input: "logc3" }, { id: "b", name: "Day", input: "acescct" }]
        Light.lookValue = Object.assign(Light.lookValue, { lut: "a", lut_on: true })
        openHome()
        const home = win.pageStack.currentItem
        home.read()
        tryVerify(() => findChild(home, "lutInput_acescct"), 2000)
        findChild(home, "lutInput_acescct").clicked()
        compare(Light.calls.join(), "setLutInput:a:acescct")

        Light.lookValue = Object.assign(Light.lookValue, { top_view: "picture" })
        cleanup()
        measuring()
        find("lutSwitch").clicked()
        compare(Light.lookValue.lut_on, false)
    }

    function test_no_lut_no_switch() {
        Light.lookValue = Object.assign(Light.lookValue, { top_view: "picture" })
        measuring()
        verify(find("frameSwitch"))
        verify(!find("lutSwitch"))
    }
    // The chart's photo is shared and the form opens with the phone's model.
    function test_a_chart_is_sent() {
        Light.lookValue = Object.assign(Light.lookValue, { top_view: "picture" })
        measuring()
        const page = win.pageStack.currentItem
        let opened = ""
        page.openLink = url => { opened = url }
        Platform.shared = []
        find("viewMenu").clicked()
        tryVerify(() => findChild(win.Overlay.overlay, "sendChart"), 2000)
        findChild(win.Overlay.overlay, "sendChart").clicked()
        compare(Platform.shared.join(), "wall-1.jpg")
        verify(opened.startsWith(page.chartForm), opened)
        verify(opened.endsWith("&model=Test%20Phone"), opened)
    }

    function openFinder() {
        openHome()
        win.pageStack.currentItem.find()
        tryCompare(win.pageStack.currentItem, "objectName", "viewfinderPage", 2000)
        waitForRendering(win.contentItem)
    }

    // The viewfinder takes the photo's camera, turns with the phone and lets both go as it is left.
    function test_the_finder_opens_the_camera_and_turns() {
        openFinder()
        compare(Capture.calls[Capture.calls.length - 1], "openFinder")
        compare(Platform.turning, Platform.Turning.Free)
        win.pageStack.pop()
        tryCompare(Platform, "turning", Platform.Turning.Upright, 2000)
        tryVerify(() => Capture.calls.includes("closeCamera"), 2000)
    }

    function test_no_finder_without_a_camera() {
        Capture.canCapture = false
        openHome()
        compare(findChild(win.pageStack.currentItem, "lightBar").startAction, null)
    }

    // The steps the camera reaches, and a tap zooms there.
    function test_the_finder_zooms_by_steps() {
        Capture.zoomMin = 0.5
        Capture.zoomMax = 4
        openFinder()
        verify(find("zoom_0.5"))
        verify(find("zoom_3"))
        verify(!find("zoom_5"))
        find("zoom_2").clicked()
        compare(Capture.zoom, 2)
        compare(find("finderZoom").text, "2×")
        verify(find("zoom_2").checked)
    }

    // Frame and LUT as the meter has them; the chart is the meter's.
    function test_the_finder_shows_frame_and_lut() {
        Light.lutsValue = [{ id: "a", name: "Show", input: "logc3" }]
        Light.lookValue = Object.assign(Light.lookValue, { lut: "a", lut_on: true })
        openFinder()
        compare(find("finderFrame").ratio, 2.39)
        find("lutSwitch").clicked()
        compare(Light.lookValue.lut_on, false)
        find("frameSwitch").clicked()
        compare(find("finderFrame").ratio, 0)
        find("viewMenu").clicked()
        tryVerify(() => findChild(win, "sendChart") !== null, 2000)
        verify(!findChild(win, "sendChart").visible)
    }
}
