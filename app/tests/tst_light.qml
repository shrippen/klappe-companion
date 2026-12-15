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
        Light.lookValue = { greenscreen: true, frame_on: true, frame_ratio: 2.39, legend: true, wave_opacity: 1, view: "false_color",
            fill: false, false_template: "arri", green_template: "wall", wave_mode: "luma", green_wave: "wall", scope_gain: false,
            scope_bright: false, scope_skin: true, scope_targets: true, mono: "luma" }
        Light.bandsValue = []
        Light.lutsValue = []
        Light.chainValue = null
        FixedCamera.traces = ({})
        Platform.felt = []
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
        Shell.templates = ({})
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
        const tile = findChild(win.pageStack.get(0), "toolTile")
        // The start page has slid back in and stands.
        tryVerify(() => {
            const left = win.pageStack.get(0).mapToItem(null, 0, 0).x
            wait(30)
            return left === 0 && win.pageStack.get(0).mapToItem(null, 0, 0).x === 0
        }, 3000)
        mouseClick(tile)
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
        verify(!find("shutter").enabled)

        FixedCamera.locked = true
        FixedCamera.response("{}", "{}")
        Light.measureJson = measured(["Links 0,9 Blenden zu dunkel"])
        FixedCamera.frame("f1")
        verify(!find("meterNote").visible)
        verify(find("wallColor").visible)
        compare(find("wallColor").tolerance, 1 / 3)
        compare(texts("wallNote").join(), "! Links 0,9 Blenden zu dunkel")

        find("shutter").clicked()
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

    function over(a, b) {
        const p = a.mapToItem(null, 0, 0)
        const q = b.mapToItem(null, 0, 0)
        return p.x < q.x + b.width && q.x < p.x + a.width && p.y < q.y + b.height && q.y < p.y + a.height
    }

    // The words on the controls as the German catalogue has them: what fits depends on them (the
    // double answers with the keys).
    readonly property var words: ({
        "ui.light.even": "in ±⅓ Blende",
        "ui.light.range": "Von %1 bis %2",
        "ui.light.key": "Wand gegen Graukarte",
        "ui.light.tool.frame": "Rahmen",
        "ui.light.tool.legend": "Legende",
        "ui.light.tool.through": "Bild dahinter",
        "ui.light.tool.gain": "2×",
        "ui.light.tool.bright": "Hell",
        "ui.light.tool.skin": "Hautlinie",
        "ui.light.tool.targets": "Ziele",
        "ui.light.mono.luma": "Luma",
        "ui.light.mono.red": "R",
        "ui.light.mono.green": "G",
        "ui.light.mono.blue": "B",
        "ui.light.tool.lut": "LUT",
        "ui.light.template.wall": "Wand in Blenden",
        "ui.camera.open": "OPEN",
        "ui.camera.fill": "FILL",
        "ui.light.short.false_color": "FLSCLR",
        "ui.light.short.picture": "IMG",
        "ui.light.short.mono": "S/W",
        "ui.light.short.wave": "WVFRM",
        "ui.light.short.scope": "VCTSCP",
        "ui.light.short.card": "Karte",
        "ui.light.short.relock": "Neu",
        "ui.light.short.greenscreen": "GRNSCR"
    })

    function sizes() {
        // The Pixel 4, on its side with and without its status bar, and upright.
        return [{ tag: "lying", width: 829, height: 392 }, { tag: "lying, low", width: 829, height: 338 },
                { tag: "upright", width: 392, height: 829 }]
    }

    function hold(data) {
        Shell.templates = words
        win.width = 420
        win.height = 800
        waitForRendering(win.contentItem)
        measuring()
        win.width = data.width
        win.height = data.height
        waitForRendering(win.contentItem)
    }

    // One view (owner, 15.12.2026), chosen on the wheel, which ticks; the next time the meter
    // opens with it.
    function test_the_wheel_turns_the_view() {
        measuring()
        compare(find("meterView").viewId, "false_color")
        find("wheel").turnTo(3)
        compare(Light.lookValue.view, "wave")
        compare(visibleNamed("wallWave").length, 1)
        compare(find("wallWave").bandTo, 1 / 3)
        tryVerify(() => !find("wallColor"), 2000, "only the view shown is made")
        compare(Platform.felt.join(), String(Platform.Touch.Detent))
        find("wheel").turnTo(5)
        compare(Platform.felt.slice(1).join(), [Platform.Touch.Stop, Platform.Touch.Detent].join())

        cleanup()
        measuring()
        compare(find("wheel").currentIndex, 4)
        compare(find("meterView").viewId, "scope")
    }

    function test_no_control_lies_on_another_data() {
        return sizes()
    }

    function test_no_control_lies_on_another(data) {
        Light.measureJson = measured(["Links 0,9 Blenden zu dunkel", "Rechts 0,5 Blenden zu hell"])
        const names = ["backButton", "wheel", "fillButton", "gearButton", "shutter", "cardButton", "relockButton", "greenButton", "evenFigure", "wallNote"]
        for (const view of ["false_color", "mono", "scope"]) {
            Light.lookValue = Object.assign(Light.lookValue, { view: view })
            cleanup()
            hold(data)
            const tools = { false_color: ["legendSwitch"], mono: ["mono_luma", "mono_blue"], scope: ["gainSwitch", "targetSwitch"] }[view]
            const all = names.filter(n => view !== "scope" || !["evenFigure", "wallNote"].includes(n)).concat(tools).map(n => ({ name: n, item: visibleNamed(n)[0] }))
            for (const one of all) {
                verify(one.item, view + ": " + one.name)
                const at = one.item.mapToItem(null, 0, 0)
                verify(at.x >= 0 && at.y >= 0 && at.x + one.item.width <= data.width && at.y + one.item.height <= data.height, view + ": " + one.name + " runs off at " + at)
                for (const other of all) {
                    verify(one === other || !over(one.item, other.item), view + ": " + one.name + " lies on " + other.name)
                }
            }
        }
    }

    // Open gate shows the whole sensor beside the controls; filled, it reaches every edge.
    function test_open_gate_or_filled_data() {
        return sizes()
    }

    function test_open_gate_or_filled(data) {
        Light.lookValue = Object.assign(Light.lookValue, { view: "picture" })
        hold(data)
        const ratio = data.width > data.height ? 4 / 3 : 3 / 4
        const guide = () => visibleNamed("frameGuide")[0]
        fuzzyCompare(guide().width / guide().height, ratio, 0.01)
        verify(guide().width <= find("stage").width + 1 && guide().height <= find("stage").height + 1, "whole")
        for (const name of ["wheel", "shutter", "frameSwitch"]) {
            verify(!over(find(name), guide()), name + " lies on the picture")
        }

        find("fillButton").clicked()
        compare(Light.lookValue.fill, true)
        waitForRendering(win.contentItem)
        fuzzyCompare(guide().width / guide().height, ratio, 0.01)
        verify(guide().width >= data.width - 1 && guide().height >= data.height - 1, "to the edge: " + guide().width + " x " + guide().height)
    }

    // Open gate: nothing lies on the picture (owner, 15.12.2026: the false colour's legend did), and
    // it stays where it is when a warning comes or goes.
    function test_open_gate_is_never_covered_data() {
        return sizes()
    }

    function test_open_gate_is_never_covered(data) {
        for (const [view, bands] of [["false_color", 0], ["false_color", 10], ["picture", 0], ["mono", 0]]) {
            Light.bandsValue = Array.from({ length: bands }, (_, i) => ({ from: i / 10, to: (i + 1) / 10, color: "green" }))
            Light.lookValue = Object.assign(Light.lookValue, { view: view })
            Light.measureJson = measured([])
            cleanup()
            hold(data)
            const picture = find("picturePlace")
            const free = () => {
                for (const name of ["legend", "wallLine", "backButton", "wheel", "fillButton", "gearButton", "shutter", "cardButton", "relockButton", "greenButton",
                                    "legendSwitch", "frameSwitch", "mono_luma"]) {
                    const item = visibleNamed(name)[0]
                    verify(!item || !over(item, picture), view + ", " + bands + " bands: " + name + " lies on the picture")
                }
            }
            free()
            const before = picture.mapToItem(null, 0, 0)
            const width = picture.width
            verify(width >= 260, "large enough: " + width)

            Light.measureJson = measured(["Links: nichts messbar, mindestens 5,0 Blenden dunkler. Ist das Wand?", "Rechts 0,5 Blenden zu hell"])
            FixedCamera.frame("f2")
            waitForRendering(win.contentItem)
            free()
            compare(picture.mapToItem(null, 0, 0), before, "it does not jump")
            compare(picture.width, width)
        }
    }

    // Without a greenscreen the numbers say nothing (owner, 15.12.2026): a plain monitor, with more
    // room for the picture; each mode keeps its own false colour.
    function test_only_a_greenscreen_is_measured_data() {
        return sizes()
    }

    function test_only_a_greenscreen_is_measured(data) {
        Light.measureJson = measured(["Links 0,9 Blenden zu dunkel"])
        Light.responseJson = JSON.stringify({ usable: true, note: "unsicher" })
        hold(data)
        for (const name of ["wallLine", "cardButton", "shutter", "evenFigure", "wallNote"]) {
            compare(visibleNamed(name).length, 1, name)
        }
        const small = find("picturePlace").height * find("picturePlace").width

        find("cardButton").clicked()
        find("greenButton").clicked()
        compare(Light.lookValue.greenscreen, false)
        verify(!win.pageStack.currentItem.carding, "the card goes with it")
        FixedCamera.frame("f2")
        waitForRendering(win.contentItem)
        for (const name of ["wallLine", "cardButton", "evenFigure", "wallNote", "meterNote"]) {
            compare(visibleNamed(name).length, 0, name)
        }
        const large = find("picturePlace").height * find("picturePlace").width
        verify(large >= small, large + " from " + small)

        find("gearButton").clicked()
        const sheet = findChild(win, "viewSheet")
        tryVerify(() => sheet.opened, 2000)
        verify(!findChild(sheet.contentItem, "choice_wall"), "no wall to show")
        // The sheet says what the two are, and turns them too.
        findChild(sheet.contentItem, "sheetTabs").activated(0)
        waitForRendering(win.contentItem)
        findChild(sheet.contentItem, "mode_greenscreen").clicked()
        tryVerify(() => !sheet.visible, 2000)
        waitForRendering(win.contentItem)
        compare(visibleNamed("evenFigure").length, 1, "at once, from the last frame")
    }

    // Owner, 15.12.2026: a picture can be kept without a greenscreen too, as seen, with how the view
    // was set in its bands.
    function test_the_monitor_keeps_the_picture_as_seen_data() {
        return [{ tag: "false colour", view: "false_color" }, { tag: "picture", view: "picture" }, { tag: "waveform", view: "wave" }]
    }

    function test_the_monitor_keeps_the_picture_as_seen(data) {
        Light.lookValue = Object.assign(Light.lookValue, { greenscreen: false, view: data.view })
        Light.measureJson = "null"
        Platform.kept = null
        Platform.still = "still-1.jpg"
        hold({ width: 829, height: 338 })
        verify(find("shutter").enabled, "also without a wall")
        find("shutter").clicked()
        tryVerify(() => Platform.kept !== null, 3000)
        compare(Platform.kept.top, "Falschfarbe · ARRI")
        const crop = Platform.kept.crop
        verify(crop.x >= 0 && crop.y >= 0 && crop.x + crop.width <= 1.001 && crop.y + crop.height <= 1.001, String(crop))
        const view = find("meterView")
        const switches = find("legendSwitch") ?? find("frameSwitch") ?? find("wave_luma")
        const edge = view.mapToItem(null, crop.x * view.width, 0).x
        verify(edge >= switches.mapToItem(null, switches.width, 0).x, "no empty ground kept beside it")
        tryCompare(Light, "calls", ["picture:still-1.jpg"], 2000)
        verify(visibleNamed("meterAnswer").length === 1, "said")

        // A full phone is told, and the shutter is free again.
        Platform.still = ""
        Platform.kept = null
        find("shutter").clicked()
        tryVerify(() => Platform.kept !== null, 3000)
        compare(Light.calls.length, 1)
        tryVerify(() => find("shutter").enabled, 2000)
    }

    function test_a_kept_picture_opens() {
        Light.measurements = { p1: JSON.stringify({ id: "p1", name: "Bild 1", time_text: "14:20", said: "Falschfarbe · ARRI", picture: null }) }
        Light.homeJson = home({ items: [{ id: "p1", kind: "picture", name: "Bild 1", time_text: "14:20", said: "Falschfarbe · ARRI", tier: "good" }] })
        openHome()
        find("lightItem").clicked()
        tryCompare(win.pageStack.currentItem, "title", "Bild 1", 2000)
        compare(find("pictureSaid").text, "Falschfarbe · ARRI")
    }

    // Owner, 15.12.2026: the waveform's signal is chosen beside it, as S/W's; a trace needs no
    // numbers of the wall.
    function test_the_waveform_is_set_beside_it_data() {
        return sizes()
    }

    function test_the_waveform_is_set_beside_it(data) {
        for (const green of [false, true]) {
            Light.lookValue = Object.assign(Light.lookValue, { greenscreen: green, view: "wave" })
            cleanup()
            hold(data)
            const names = ["wave_luma", "wave_red", "wave_green", "wave_blue", "wave_parade", "throughSwitch"].concat(green ? ["wave_wall"] : [])
            const wave = visibleNamed(green ? "wallWave" : "pixelWave")[0]
            for (const name of names) {
                const item = visibleNamed(name)[0]
                verify(item, name)
                const at = item.mapToItem(null, 0, 0)
                verify(at.x >= 0 && at.y >= 0 && at.x + item.width <= data.width && at.y + item.height <= data.height, name + " runs off at " + at)
                verify(!over(item, wave), name + " lies on the waveform")
                for (const other of names.concat(["wheel", "shutter", "fillButton"])) {
                    verify(other === name || !over(item, visibleNamed(other)[0]), name + " lies on " + other)
                }
            }
            compare(visibleNamed("wave_wall").length, green ? 1 : 0)
            compare(visibleNamed("wallLine").length, 0)
            find("wave_red").clicked()
            compare(Light.lookValue[green ? "green_wave" : "wave_mode"], "red")
        }
        Light.lookValue = Object.assign(Light.lookValue, { view: "scope" })
        cleanup()
        hold(data)
        compare(visibleNamed("wallLine").length, 0)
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

    // On the Pixel 4 the switches covered the waveform's axes (15.12.2026).
    function test_the_waveform_is_free_data() {
        return sizes()
    }

    function test_the_waveform_is_free(data) {
        for (const fill of [false, true]) {
            Light.lookValue = Object.assign(Light.lookValue, { view: "wave", fill: fill })
            cleanup()
            hold(data)
            const wave = visibleNamed("wallWave")[0]
            for (const name of ["backButton", "wheel", "gearButton", "shutter", "throughSwitch"]) {
                verify(!over(visibleNamed(name)[0], wave), name + " lies on the waveform, filled " + fill)
            }
            // The numbers are not shown here and leave no gap.
            const below = data.width > data.height ? data.height : find("wave_wall").mapToItem(null, 0, 0).y
            verify(below - wave.mapToItem(null, 0, wave.height).y <= KanteStyle.unit(20), "a gap below: " + wave.mapToItem(null, 0, wave.height).y + " of " + below)
            verify(wave.height >= 180, "high enough to read: " + wave.height)
        }
    }

    function openSheet() {
        find("gearButton").clicked()
        tryVerify(() => findChild(win.Overlay.overlay, "sheetTabs"), 2000)
        waitForRendering(win.contentItem)
        return win.Overlay.overlay
    }

    // The quick switches save the look at once; the sheet takes a frame typed as width and height.
    function test_switches_and_frame_are_kept() {
        Light.lookValue = Object.assign(Light.lookValue, { view: "picture" })
        measuring()
        const before = Light.looks
        find("frameSwitch").clicked()
        compare(Light.lookValue.frame_on, false)
        verify(Light.looks > before)
        compare(visibleNamed("frameGuide")[0].ratio, 0)

        const menu = openSheet()
        findChild(menu, "frameWidth").text = "1920"
        findChild(menu, "frameHeight").text = "1080"
        findChild(menu, "frameTake").clicked()
        fuzzyCompare(Light.lookValue.frame_ratio, 16 / 9, 0.001)
        compare(Light.lookValue.frame_on, true)
    }

    // Behind the gear, in the middle of the window, the settings of the view shown first.
    function test_the_sheet_opens_in_the_middle_data() {
        return sizes()
    }

    function test_the_sheet_opens_in_the_middle(data) {
        for (const [view, first] of [["wave", "mode_monitor"], ["picture", "framePreset"], ["false_color", "choice_arri"], ["scope", "mode_greenscreen"]]) {
            Light.lookValue = Object.assign(Light.lookValue, { view: view })
            cleanup()
            hold(data)
            const menu = openSheet()
            const item = findChild(menu, first)
            tryVerify(() => {
                const at = item.mapToItem(null, 0, 0)
                return at.y >= 0 && at.y + item.height < data.height * 0.8
            }, 2000, first + " is in sight")
            // The popup's own item: centred, inside the window.
            let sheet = item
            while (sheet.parent !== menu) {
                sheet = sheet.parent
            }
            tryVerify(() => Math.abs(sheet.x + sheet.width / 2 - data.width / 2) < 2 && Math.abs(sheet.y + sheet.height / 2 - data.height / 2) < 2, 2000)
            verify(sheet.width <= data.width && sheet.height <= data.height)
            // Owner, 15.12.2026: the sheet was cut off on the Pixel 4 on its side. Each tab shows whole.
            const tabs = findChild(menu, "sheetTabs")
            for (let i = 0; i < tabs.model.length; ++i) {
                tabs.activated(i)
                waitForRendering(win.contentItem)
                const scroll = findChild(menu, "sheetScroll")
                verify(scroll.contentHeight <= scroll.height + 1, tabs.model[i] + " is cut: " + scroll.contentHeight + " in " + scroll.height)
                const longest = findChild(menu, "choice_wall")
                verify(!longest || longest.width >= longest.implicitWidth, "the longest choice is not cut")
            }
            keyClick(Qt.Key_Escape)
            // This sheet, not an earlier page's: while it fades it takes the next tap.
            tryVerify(() => !(tabs?.visible ?? false), 2000)
        }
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
        find("shutter").clicked()
        verify(find("cardFrame").visible, "the card is still to be measured")
        compare(find("meterAnswer").text, "! " + Texts.t("ui.error.card_uneven"))
        tryVerify(() => win.errorSeen, 1000, "told on the page, not in the window's bar")

        Light.failKey = ""
        find("shutter").clicked()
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
        verify(!find("shutter").enabled)
        FixedCamera.error = "ui.error.camera_fixed"
        compare(find("meterNote").text, Texts.t("ui.error.camera_fixed"))
    }

    // On the Pixel 4 "Graukarte" and "Neu einstellen" were cut side by side.
    function test_the_buttons_have_room_for_their_words_data() {
        return [{ tag: "upright", width: 392, height: 829 }, { tag: "lying", width: 829, height: 392 }]
    }

    function test_the_buttons_have_room_for_their_words(data) {
        win.width = data.width
        win.height = data.height
        Shell.templates = words
        openMeter()
        for (const name of ["cardButton", "relockButton", "fillButton"]) {
            verify(find(name).width >= find(name).implicitWidth, name + ": " + find(name).width + " of " + find(name).implicitWidth)
        }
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
        tryCompare(win.pageStack, "depth", 2, 2000)
        compare(Platform.turning, Platform.Turning.Upright)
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


    // A maker's scale colours every pixel, with its bands as the legend.
    function test_a_maker_scale_colours_per_pixel() {
        measuring()
        const menu = openSheet()
        Light.bandsValue = [{ from: 0.38, to: 0.42, color: "green" }]
        findChild(menu, "choice_arri").clicked()
        compare(Light.lookValue.green_template, "arri")
        tryVerify(() => visibleNamed("legend").length === 1, 2000)
        const legend = visibleNamed("legend")[0]
        compare(legend.entries.length, 1)
        compare(legend.entries[0].text, "38–42 %")
        tryVerify(() => !find("wallColor"), 2000, "the wall's own grid is gone")
    }

    // On the Pixel 4 ARRI's nine bands ran behind the numbers (15.12.2026). Ten here: as high as
    // nine in the phone's larger type.
    function test_a_long_legend_stays_above_the_numbers_data() {
        return sizes()
    }

    function test_a_long_legend_stays_above_the_numbers(data) {
        Light.bandsValue = Array.from({ length: 10 }, (_, i) => ({ from: i / 10, to: (i + 1) / 10, color: "green" }))
        Light.measureJson = measured(["Oben links 5,0 Blenden zu dunkel"])
        for (const fill of [false, true]) {
            Light.lookValue = Object.assign(Light.lookValue, { false_template: "arri", fill: fill })
            cleanup()
            hold(data)
            for (const name of ["wallLine", "legendSwitch", "gearButton", "shutter"]) {
                verify(!over(visibleNamed("legend")[0], visibleNamed(name)[0]), name + ", filled " + fill)
            }
            verify(visibleNamed("legend")[0].mapToItem(null, 0, 0).y >= 0)
        }
    }

    // The waveform's mode comes from its menu; the camera draws only what is shown.
    function test_the_camera_draws_only_shown_traces() {
        measuring()
        compare(FixedCamera.traces.wave ?? "", "", "the wall's own waveform needs no traces")
        verify(!FixedCamera.traces.scope)

        Light.lookValue = Object.assign(Light.lookValue, { view: "scope" })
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
        Light.lookValue = Object.assign(Light.lookValue, { view: "wave" })
        measuring()
        find("wave_parade").clicked()
        compare(Light.lookValue.green_wave, "parade")
        compare(FixedCamera.traces.wave, "parade")
        tryVerify(() => visibleNamed("pixelWave").length === 1, 2000)
        compare(visibleNamed("pixelWave")[0].panes.join(), "ui.light.mono.red,ui.light.mono.green,ui.light.mono.blue", "the panes are named from the catalogue")
        compare(FixedCamera.traces.turn % 180, 0, "on its side the waveform follows the sensor")
    }

    function test_mono_takes_one_channel() {
        Light.lookValue = Object.assign(Light.lookValue, { view: "mono" })
        measuring()
        find("mono_red").clicked()
        compare(Light.lookValue.mono, "red")
        verify(find("mono_red").checked)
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

        Light.lookValue = Object.assign(Light.lookValue, { view: "picture" })
        cleanup()
        measuring()
        find("lutSwitch").clicked()
        compare(Light.lookValue.lut_on, false)
    }

    function test_no_lut_no_switch() {
        Light.lookValue = Object.assign(Light.lookValue, { view: "picture" })
        measuring()
        verify(find("frameSwitch"))
        verify(!find("lutSwitch"))
    }
    // The chart's photo is shared and the form opens with the phone's model.
    function test_a_chart_is_sent() {
        Light.lookValue = Object.assign(Light.lookValue, { view: "picture" })
        measuring()
        const page = win.pageStack.currentItem
        let opened = ""
        page.openLink = url => { opened = url }
        Platform.shared = []
        openSheet()
        findChild(win.Overlay.overlay, "sendChart").clicked()
        compare(Platform.shared.join(), "wall-1.jpg")
        verify(opened.startsWith(page.chartForm), opened)
        verify(opened.endsWith("&model=Test%20Phone"), opened)
    }
}
