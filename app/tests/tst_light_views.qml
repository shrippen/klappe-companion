import QtQuick
import QtTest
import QtQuick.Controls
import Companion.Bridge
import Companion.Platform
import Kante
import "../qml/licht"
import "../qml/shell"

// The light module's views: what is chosen and set beside them, the settings sheet, and that nothing
// lies on anything, upright and on its side.
LightCase {
    name: "LightViews"
    when: windowShown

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
        FixedCamera.frame("f3")
        waitForRendering(win.contentItem)
        compare(visibleNamed("evenFigure").length, 1, "with the first frame of its own")
    }

    // Owner, 15.12.2026: a picture can be kept without a greenscreen too, the camera's beside the
    // view, with a line under both. A picture without a LUT is the camera's already.
    function test_the_monitor_keeps_the_picture_and_the_view_data() {
        const views = [["false_color", true], ["picture", false], ["mono", true], ["wave", true], ["scope", true]]
        const rows = []
        for (const size of sizes()) {
            for (const [view, paired] of views) {
                rows.push(Object.assign({}, size, { tag: size.tag + " " + view, view: view, paired: paired }))
            }
        }
        return rows
    }

    function test_the_monitor_keeps_the_picture_and_the_view(data) {
        Light.lookValue = Object.assign(Light.lookValue, { greenscreen: false, view: data.view, fill: true, legend: true })
        Light.bandsValue = Array.from({ length: 9 }, (_, i) => ({ from: i / 10, to: (i + 1) / 10, color: "green" }))
        Light.measureJson = "null"
        Platform.kept = null
        Platform.still = "still-1.jpg"
        hold(data)
        verify(find("shutter").enabled, "also without a wall")
        find("shutter").clicked()

        const card = findChild(win, "stillCard")
        const plain = findChild(card, "keptPlain")
        const seen = findChild(card, "keptSeen")
        const line = findChild(card, "stillLine")
        waitForRendering(win.contentItem)
        compare(plain.visible, data.paired)
        verify(!data.paired || seen.x >= plain.x + plain.width || seen.y >= plain.y + plain.height, "side by side or below")
        const shown = findChild(seen, "legend")
        verify(!shown || !shown.visible, "its legend is in the line")
        compare(findChild(card, "stillScale").visible, data.view === "false_color")
        fuzzyCompare(line.y, findChild(card, "stillPictures").height, 1, "under the pictures")
        for (const name of ["stillTitle", "stillSub", "stillPlace", "stillWhen", "stillScale"]) {
            const item = findChild(line, name)
            if (!item.visible) {
                continue
            }
            const at = item.mapToItem(card, 0, 0)
            const end = item.mapToItem(card, item.width, item.height)
            verify(at.x >= 0 && end.x <= card.width + 1 && end.y <= card.height + 1, name + " runs off at " + end + " of " + card.width + " x " + card.height)
            verify(!item.truncated, name + " is cut: " + item.text)
            for (const other of ["stillTitle", "stillSub", "stillMore", "stillPlace", "stillWhen", "stillScale"]) {
                const second = findChild(line, other)
                const p = item.mapToItem(line, 0, 0)
                const q = second.mapToItem(line, 0, 0)
                // To a pixel: the layout rounds.
                const apart = p.x + 1 >= q.x + second.width || q.x + 1 >= p.x + item.width || p.y + 1 >= q.y + second.height || q.y + 1 >= p.y + item.height
                verify(other === name || !second.visible || apart, name + " lies on " + other)
            }
        }

        tryVerify(() => Platform.kept !== null, 3000)
        tryCompare(Light, "calls", ["picture:still-1.jpg"], 2000)
        tryVerify(() => visibleNamed("meterAnswer").length === 1, 2000, "said")
    }

    // Upright on the Pixel 4 the vectorscope's switches stood one below another (15.12.2026): the
    // page is made in the background, and the row was measured before its switches were there.
    Component {
        id: switchRow

        Loader {
            asynchronous: true
            sourceComponent: ViewTools {
                viewId: "scope"
                room: 2000
            }
        }
    }
    function test_switches_made_in_the_background_stand_in_a_row() {
        const loader = createTemporaryObject(switchRow, win.contentItem)
        tryVerify(() => loader.item !== null, 2000)
        const names = ["gainSwitch", "brightSwitch", "skinSwitch", "targetSwitch"]
        tryVerify(() => names.every(name => findChild(loader.item, name)?.y === 0), 2000, "the row is " + loader.item.width + " wide")
    }

    // A full phone is told, and the shutter is free again.
    function test_a_picture_not_written_is_told() {
        Light.lookValue = Object.assign(Light.lookValue, { greenscreen: false, view: "false_color" })
        Platform.still = ""
        Platform.kept = null
        hold({ width: 829, height: 338 })
        find("shutter").clicked()
        verify(!find("shutter").enabled, "one at a time")
        tryVerify(() => Platform.kept !== null, 3000)
        tryVerify(() => find("shutter").enabled, 2000)
        compare(Light.calls.length, 0)
        verify(find("meterAnswer").text.startsWith("!"))
        Platform.still = "still-1.jpg"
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

        // It stays with the project, until it is removed.
        wait(700)
        const again = openSheet()
        compare(findChild(again, "frameOwn").text, "1920 : 1080")
        findChild(again, "frameRemove").clicked()
        tryVerify(() => findChild(again, "frameOwn") === null, 1000)
        compare(Light.ownFrames.length, 0)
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
            tryVerify(() => Math.abs(sheet.x + sheet.width / 2 - data.width / 2) < 2 && Math.abs(sheet.y + sheet.height / 2 - data.height / 2) < 2, 2000, "centred")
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

    // The look LUTs: loaded behind the gear, switched on the picture view.
    function test_a_lut_is_chosen_and_switched() {
        Light.lutsValue = [{ id: "a", name: "Show", input: "logc3" }, { id: "b", name: "Day", input: "acescct" }]
        Light.lookValue = Object.assign(Light.lookValue, { lut: "a", lut_on: true })
        Light.lookValue = Object.assign(Light.lookValue, { view: "picture" })
        measuring()
        find("gearButton").clicked()
        const sheet = () => findChild(win, "viewSheet")
        tryVerify(() => sheet() && sheet().opened, 2000)
        findChild(sheet().contentItem, "sheetTabs").activated(3)
        tryVerify(() => findChild(sheet().contentItem, "lutInput_acescct"), 2000)
        findChild(sheet().contentItem, "lutInput_acescct").clicked()
        compare(Light.calls.join(), "setLutInput:a:acescct")
        findChild(sheet().contentItem, "lutItem").clicked()
        compare(win.pageStack.currentItem.look.lut, "a", "the page knows it at once")
        sheet().close()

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

    // Turned on its side the old picture stood for 1.4 s on the Pixel 4: the two pages below, out of
    // sight, were laid out for the new window too (15.12.2026).
    function test_the_pages_below_are_not_laid_out() {
        win.width = 392
        win.height = 774
        measuring()
        const below = [win.pageStack.get(0)]
        tryVerify(() => below.every(page => !page.visible), 2000, "out of sight and not drawn")
        // The column has closed up over them already: done on the first turn only, the page stood
        // half off the screen meanwhile, dark for half a second.
        tryCompare(win.pageStack.columnView, "contentX", 0, 1000)
        tryCompare(win.pageStack.currentItem, "x", 0, 1000)
        win.width = 829
        win.height = 338
        waitForRendering(win.contentItem)
        tryVerify(() => find("cameraFrame").width === 829, 2000)

        // Left on its side, the phone turns back upright meanwhile: each is there again, as large as
        // the window, and nothing of the meter stays on it.
        const meter = win.pageStack.currentItem
        find("backButton").clicked()
        win.width = 392
        win.height = 774
        tryVerify(() => win.pageStack.currentItem === below[0], 2000)
        verify(below[0].visible, "seen at once")
        wait(1000)
        verify(!(meter?.visible ?? false), "the meter stays at " + meter?.mapToItem(null, 0, 0) + " in " + meter?.parent)
        tryVerify(() => below[0].mapToItem(null, 0, 0).x === 0 && below[0].width === 392, 2000)
    }
}
