import QtQuick
import QtTest
import QtQuick.Controls
import Companion.Bridge
import Companion.Platform
import Kante

// The Sucher module (E-30): its tile, the camera format, the fields of a still's line, the locations, the viewfinder
// with its focal lengths and shutter, and a kept still.
TestCase {
    name: "Sucher"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        Shell.homeProjects = []
        Sucher.project = true
        Sucher.calls = []
        Sucher.stillsValue = ({ "a-hof": [{ id: "s1", name: "Tor", note: "", place: "a-hof", place_name: "Burghof",
            file: "/nowhere/s1.jpg", time: "09:41", focal: "50 mm", format: "Super 35" }] })
        Sucher.fieldsValue = [{ key: "format", name: "Kameraformat", shown: true }, { key: "place", name: "Drehort", shown: false }]
        Finder.calls = []
        Finder.ready = false
        Finder.focal = 35
        Finder.reach = 0
        Finder.share = 1
        Finder.scale = 1
        Finder.widest = 0
        Sucher.lensesValue = { kind: "set", set: [18, 25, 35, 50, 85, 135], zoom_min: 18, zoom_max: 135 }
        Sucher.scaleValue = 1
        Finder.error = ""
        Finder.available = true
        Position.fix = ({})
        Position.granted = true
        Position.asked = 0
        Platform.kept = null
        Platform.still = "still-1.jpg"
        Sucher.lookValue = { frame_on: true, frame_ratio: 2.39, lut: null, lut_on: false, fill: false }
        Light.lutsValue = []
        Light.chainValue = null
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

    // The start page's tile of the Sucher.
    function openCamera() {
        const tiles = []
        const walk = item => {
            for (let i = 0; i < item.children.length; i++) {
                const child = item.children[i]
                if (child.objectName === "toolTile" && child.key === "sucher" && child.visible) {
                    tiles.push(child)
                }
                walk(child)
            }
        }
        walk(win.pageStack.get(0))
        verify(tiles.length > 0, "the start page has the Sucher's tile")
        mouseClick(tiles[0])
        tryCompare(win.pageStack.currentItem, "objectName", "finderPage", 2000)
    }

    // The stills by location, behind the button beside the shutter.
    function openHome() {
        openCamera()
        find("keptButton").clicked()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["sucher/ListPage"], 2000)
    }

    // The viewfinder at a location, from the location's page.
    function openFinder() {
        openHome()
        win.pageStack.currentItem.push("PlacePage", { place: "a-hof", placeName: "Burghof" })
        tryVerify(() => win.pageStack.currentItem === win.pages.items["sucher/PlacePage"], 2000)
        win.pageStack.currentItem.footer.mainAction.trigger()
        tryCompare(win.pageStack.currentItem, "objectName", "finderPage", 2000)
        waitForRendering(win.contentItem)
    }

    function openSheet(tab) {
        find("gearButton").clicked()
        const sheet = () => findChild(win, "viewSheet")
        tryVerify(() => sheet() && sheet().opened, 2000)
        findChild(sheet().contentItem, "sheetTabs").activated(tab)
        return sheet()
    }

    // Owner, 15.12.2026: the gear leads to the module's settings, and back from there to the camera
    // at its location.
    function test_all_settings_go_back_to_the_camera() {
        Shell.homeProjects = [{ id: "p1", name: "Nachtwache", days: [], takes: 0 }]
        openFinder()
        const sheet = openSheet(1)
        findChild(sheet.contentItem, "allSettings").clicked()
        tryVerify(() => win.pageStack.currentItem.section === "sucher", 2000)
        const page = win.pageStack.currentItem
        tryVerify(() => findChild(page, "foot_place") !== null, 3000)
        findChild(page, "foot_place").clicked()
        compare(Sucher.calls[Sucher.calls.length - 1], 'fields:["format","place"]')

        page.back()
        tryCompare(win.pageStack.currentItem, "objectName", "finderPage", 2000)
        compare(win.pageStack.currentItem.place, "a-hof")
    }

    // Review of #191: on its side, with the pages below hidden (600 ms after the camera came), the
    // settings closed again at once and the start page stood there.
    function test_on_its_side_all_settings_open_from_a_location() {
        Shell.homeProjects = [{ id: "p1", name: "Nachtwache", days: [], takes: 0 }]
        openFinder()
        win.width = 829
        win.height = 392
        wait(1000)
        findChild(openSheet(1).contentItem, "allSettings").clicked()
        wait(1000)
        compare(win.pageStack.currentItem.section, "sucher")

        // A page beside the settings goes too, with the system's back as with the button.
        win.pageStack.currentItem.push("shell/AccountPage", {})
        wait(1000)
        win.pageStack.goBack()
        wait(1000)
        win.pageStack.currentItem.back()
        wait(1000)
        compare(win.pageStack.currentItem.objectName, "finderPage")
        compare(win.pageStack.currentItem.place, "a-hof")
        win.pageStack.currentItem.close()
        wait(1000)
        verify(win.pageStack.currentItem === win.pages.items["sucher/PlacePage"], "the camera was over its location")
    }

    // Review of #191: left by the menu, every page turned with the phone from then on.
    function test_left_by_the_menu_the_settings_stop_turning() {
        Shell.homeProjects = [{ id: "p1", name: "Nachtwache", days: [], takes: 0 }]
        openFinder()
        findChild(openSheet(1).contentItem, "allSettings").clicked()
        tryVerify(() => win.pageStack.currentItem.section === "sucher", 2000)
        compare(Platform.turning, Platform.Turning.Free)

        win.pageStack.pop(win.pageStack.get(0))

        tryCompare(Platform, "turning", Platform.Turning.Upright, 2000)
    }

    function test_without_a_project_it_says_so() {
        Sucher.project = false
        Finder.calls = []
        openCamera()
        verify(find("finderNote").visible)
        Finder.ready = true
        verify(!find("shutter").enabled, "nothing to keep without a project")
        verify(!Finder.calls.includes("open"))
        find("keptButton").clicked()
        tryVerify(() => find("sucherNoProject")?.visible === true, 2000)
    }

    // Owner, 15.12.2026: the camera comes first; the stills are behind it, and both ways back from
    // there lead to the camera, without a location.
    function test_the_tile_opens_the_camera_and_the_list_goes_back_to_it() {
        Finder.calls = []
        openCamera()
        verify(Finder.calls.includes("open"))
        for (const back of [() => win.pageStack.currentItem.back(), () => win.pageStack.goBack()]) {
            find("keptButton").clicked()
            tryVerify(() => win.pageStack.currentItem === win.pages.items["sucher/ListPage"], 2000)
            compare(win.pageStack.depth, 2, "in place of the camera")
            back()
            tryCompare(win.pageStack.currentItem, "objectName", "finderPage", 2000)
            compare(win.pageStack.depth, 2)
            wait(700)
        }
        find("backButton").clicked()
        tryCompare(win.pageStack, "depth", 1, 2000)
    }

    // From a location the stills are the page below; the next opening has none.
    function test_the_location_is_left_with_the_viewfinder() {
        openFinder()
        find("keptButton").clicked()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["sucher/PlacePage"], 2000)
        win.pageStack.pop(win.pageStack.get(0))
        wait(700)
        openCamera()
        compare(win.pageStack.currentItem.place, "")
    }

    function test_the_locations_and_their_counts_show() {
        openHome()
        const page = win.pageStack.currentItem
        tryVerify(() => page.places.length === 2, 2000)
        compare(page.places.map(p => p.count), [0, 1])
    }

    // What the line under a still says is chosen field by field.
    function test_a_field_of_the_line_is_turned_on_and_off() {
        openCamera()
        const sheet = openSheet(4)
        const chip = name => findChild(sheet.contentItem, name)
        tryVerify(() => chip("foot_place") !== null, 2000)
        verify(chip("foot_place").height >= KanteStyle.unit(48), "high enough for a finger")
        chip("foot_place").clicked()
        compare(Sucher.calls.join(), 'fields:["format","place"]')
        tryVerify(() => chip("foot_format") !== null, 2000)
        chip("foot_format").clicked()
        compare(Sucher.fieldsValue.filter(f => f.shown).map(f => f.key).join(), "place")
    }

    function test_the_finder_opens_the_camera_at_the_place() {
        openFinder()
        verify(Finder.calls.includes("open"))
        compare(find("finderSaid").text, "Burghof")
        compare(Finder.format.width, 24.89)
    }

    // "ARRI Alexa Mini LF Open Gate" was cut on the Pixel 4, on its side and upright (15.12.2026).
    function test_the_camera_formats_are_whole() {
        Sucher.formatsValue = [{ name: "Super 35", width_mm: 24.89, height_mm: 18.66 }, { name: "ARRI Alexa Mini LF Open Gate", width_mm: 36.7, height_mm: 25.54 }]
        for (const size of [[829, 338], [392, 774]]) {
            win.width = size[0]
            win.height = size[1]
            openCamera()
            const sheet = openSheet(3)
            const choice = () => findChild(sheet.contentItem, "choice_ARRI Alexa Mini LF Open Gate")
            tryVerify(() => choice() !== null, 2000)
            tryVerify(() => choice().width >= choice().implicitWidth, 2000, size + ": " + choice().width + " of " + choice().implicitWidth)
            sheet.close()
            find("backButton").clicked()
            tryCompare(win.pageStack, "depth", 1, 2000)
            wait(700)
        }
    }

    // Owner, 15.12.2026: the focal length is set on Licht's wheel.
    function test_the_wheel_sets_the_focal_length() {
        Shell.templates = { "ui.sucher.focal": "%1 mm · %2" }
        openFinder()
        const wheel = find("wheel")
        compare(wheel.names.join(), "18,25,35,50,85,135")
        compare(wheel.currentIndex, 2)
        wheel.turnTo(4)
        compare(Finder.focal, 85)
        compare(wheel.currentIndex, 4)
        compare(find("finderFocal").text.indexOf("85 mm") === 0, true)

        // In tenths, as the still's band says it.
        // Set by two fingers, the wheel goes along to the nearest.
        Finder.focal = 35.44
        compare(wheel.currentIndex, 2)
        compare(Finder.focal, 35.44, "without turning it there")
        compare(find("finderFocal").text.indexOf("35,4 mm") === 0, true, find("finderFocal").text)
        Shell.templates = {}
    }

    // CodeRabbit on #199: the sheet kept the set it was opened with, and the next change here
    // brought back a focal length taken out in the settings meanwhile.
    function test_a_lens_taken_out_elsewhere_stays_out() {
        Sucher.lensesValue = { kind: "set", set: [18, 35, 50], zoom_min: 24, zoom_max: 70 }
        openFinder()
        const sheet = openSheet(0).contentItem
        Sucher.lensesValue = { kind: "set", set: [35, 50], zoom_min: 24, zoom_max: 70 }
        findChild(sheet, "lensKind").activated(1)
        compare(Sucher.lensesValue.set.join(), "35,50")
    }

    // Review of #199: adding and taking out wrote the old set back too.
    function test_adding_a_lens_keeps_what_changed_elsewhere() {
        Sucher.lensesValue = { kind: "set", set: [18, 35, 50], zoom_min: 24, zoom_max: 70 }
        openFinder()
        const sheet = openSheet(0).contentItem
        Sucher.lensesValue = { kind: "set", set: [35, 50], zoom_min: 24, zoom_max: 70 }
        findChild(sheet, "lensOwn").text = "75"
        findChild(sheet, "lensAdd").clicked()
        compare(Sucher.lensesValue.set.join(), "35,50,75")

        Sucher.lensesValue = { kind: "set", set: [21, 50], zoom_min: 24, zoom_max: 70 }
        findChild(sheet, "lens_50").clicked()
        compare(Sucher.lensesValue.set.join(), "21")
    }

    // Review of #199: the sheet is kept, and another project's lenses did not reach it.
    function test_the_sheet_follows_the_projects_lenses() {
        openFinder()
        const sheet = openSheet(0)
        sheet.close()
        tryVerify(() => !sheet.visible, 2000)
        Sucher.lensesValue = { kind: "set", set: [21, 40], zoom_min: 24, zoom_max: 70 }
        Shell.bump()
        openSheet(0)
        tryVerify(() => findChild(sheet.contentItem, "lens_21") !== null, 2000)
        compare(findChild(sheet.contentItem, "lens_18"), null)
    }

    // Review of #199: upright a Pixel 4 reaches 26,5 mm, and the page opened at 18 mm, made
    // smaller and hatched, though nobody had turned that far.
    function test_it_opens_with_a_lens_the_phone_can_show() {
        Finder.focal = 19.9
        Finder.widest = 26.5
        openFinder()
        Finder.ready = true
        compare(Finder.focal, 35)

        win.pageStack.currentItem.turn(18)
        compare(Finder.focal, 18, "further by hand")
        win.pageStack.currentItem.read()
        compare(Finder.focal, 18)
    }

    function test_a_set_wider_than_the_phone_opens_all_the_same() {
        Sucher.lensesValue = { kind: "set", set: [12, 18], zoom_min: 10, zoom_max: 20 }
        Finder.focal = 19.9
        Finder.widest = 26.5
        openFinder()
        Finder.ready = true
        compare(Finder.focal, 18)
    }

    // Second review of #199: rounded down to tenths, a zoom stood a hair below what the phone shows,
    // and the page opened with the warning for it.
    function test_a_zoom_opens_not_wider_than_the_phone_data() {
        return [{ widest: 38.316, at: 38.4 }, { widest: 28.737, at: 28.8 }, { widest: 26.415, at: 26.5 }, { widest: 26.5, at: 26.5 }]
    }
    function test_a_zoom_opens_not_wider_than_the_phone(data) {
        Sucher.lensesValue = { kind: "zoom", set: [35], zoom_min: 18, zoom_max: 135 }
        Finder.focal = 19.9
        Finder.widest = data.widest
        openFinder()
        Finder.ready = true
        compare(Finder.focal, data.at)
    }

    function test_a_lens_chosen_before_the_first_picture_stays() {
        Finder.focal = 19.9
        Finder.widest = 26.5
        openFinder()
        win.pageStack.currentItem.turn(25)
        const chosen = Finder.focal
        Finder.ready = true
        compare(Finder.focal, chosen)
    }

    function test_a_change_elsewhere_leaves_what_is_typed() {
        Sucher.lensesValue = { kind: "zoom", set: [35], zoom_min: 18, zoom_max: 135 }
        openFinder()
        const sheet = openSheet(0).contentItem
        const least = findChild(sheet, "zoomMin")
        least.forceActiveFocus()
        least.selectAll()
        keyClick(Qt.Key_2)
        keyClick(Qt.Key_4)
        compare(least.text, "24")
        Shell.bump()
        compare(least.text, "24")
    }

    // The settings of the Sucher read their look again after a change from elsewhere.
    function test_the_settings_follow_a_change_elsewhere() {
        const section = createTemporaryObject(Qt.createComponent("../qml/sucher/FinderSettings.qml"), win.contentItem, { width: 360 })
        const before = section.ratio
        Sucher.lookValue = Object.assign({}, Sucher.lookValue, { frame_ratio: before + 1 })
        Shell.bump()
        tryCompare(section, "ratio", before + 1)
    }

    function test_the_match_can_be_reset_while_it_runs() {
        Finder.ready = true
        Sucher.setScale(0.9)
        openFinder()
        findChild(openSheet(0).contentItem, "matchStart").clicked()
        find("matchLarger").clicked()
        findChild(openSheet(0).contentItem, "matchReset").clicked()
        compare(Finder.scale, 1)
        win.pageStack.currentItem.endTuning(true)
        compare(Sucher.scale(), 1)
    }

    // Review of #201: the wheel went on setting the exposure, and the film camera's focal length
    // could not be set.
    function test_the_match_takes_the_wheel_from_the_exposure() {
        openFinder()
        Finder.ready = true
        const page = win.pageStack.currentItem
        page.expose("exposing", true)
        findChild(openSheet(0).contentItem, "matchStart").clicked()
        verify(page.tuning)
        verify(!page.exposing)
    }

    // Review of #199: a change of the view put the running match back without a word.
    function test_the_match_goes_on_when_the_view_changes() {
        openFinder()
        Finder.ready = true
        findChild(openSheet(0).contentItem, "matchStart").clicked()
        find("matchLarger").clicked()
        const scale = Finder.scale
        win.pageStack.currentItem.change("fill", true)
        compare(Finder.scale, scale)
    }

    // Owner, 15.12.2026: a set of one's own, or a zoom turned freely between its ends.
    function test_the_projects_lenses_are_on_the_wheel() {
        Sucher.lensesValue = { kind: "set", set: [21, 40, 75], zoom_min: 24, zoom_max: 70 }
        openFinder()
        Finder.ready = true
        compare(find("wheel").names.join(), "21,40,75")
        compare(Finder.focal, 40, "35 is no lens of the set")

        const sheet = openSheet(0).contentItem
        findChild(sheet, "lensOwn").text = "32,5"
        findChild(sheet, "lensAdd").clicked()
        compare(find("wheel").names.join(), "21,32,5,40,75", "in order after the session sorted it")
        findChild(sheet, "lens_21").clicked()
        compare(Sucher.lensesValue.set.includes(21), false)
        findChild(sheet, "lensOwn").text = "weit"
        findChild(sheet, "lensAdd").clicked()
        verify(findChild(sheet, "lensOwn").invalid)

        findChild(sheet, "lensKind").activated(1)
        compare(find("wheel").visible, false)
        const zoom = find("zoomWheel")
        compare([zoom.from, zoom.to], [24, 70])
        compare(zoom.marks.join(), "24,35,50,70")
        zoom.turnTo(zoom.place(42.04))
        compare(Finder.focal, 42, "in tenths")
        zoom.turnTo(9)
        compare(Finder.focal, 70)

        findChild(sheet, "zoomMax").text = "20"
        findChild(sheet, "zoomTake").clicked()
        verify(findChild(sheet, "zoomMax").invalid, "shorter than the shortest")
        compare(Sucher.lensesValue.zoom_max, 70)
        findChild(sheet, "zoomMax").text = "50"
        findChild(sheet, "zoomTake").clicked()
        compare(Finder.focal, 50, "the lens cannot stand beyond its end")
    }

    // Wider than the phone: the picture shrinks in the middle, the frame and the still keep the
    // whole view, the rest is hatched (owner, 15.12.2026).
    function test_wider_than_the_phone_the_missing_part_is_shown() {
        openFinder()
        const page = win.pageStack.currentItem
        Finder.ready = true
        page.contentRect = Qt.rect((find("stage").width - 400) / 2, (find("stage").height - 300) / 2, 400, 300)
        const whole = page.crop()
        verify(!find("missingView").visible)
        Finder.reach = 1
        Finder.share = 0.8
        compare(page.crop(), whole)
        compare(page.pictureRect.width, 320)
        fuzzyCompare(page.pictureRect.x + page.pictureRect.width / 2, page.wholeRect.x + page.wholeRect.width / 2, 0.01)
        fuzzyCompare(page.pictureRect.y + page.pictureRect.height / 2, page.wholeRect.y + page.wholeRect.height / 2, 0.01)
        verify(find("missingView").visible)
        // Slanted by half, the stripes reach the corners only from beyond them (Pixel 4, 15.12.2026).
        const stripes = find("missingStripes")
        compare([stripes.x, stripes.width], [-150, 700])
        compare(find("finderFrame").width, 400)
        compare(find("missingView").parent, find("finderPreview").parent.parent, "in the still too")
    }

    // Owner, 15.12.2026: the exposure can be set by hand, on the same wheel.
    function test_the_exposure_is_set_on_the_wheel() {
        openFinder()
        Finder.ready = true
        const focal = Finder.focal
        verify(find("frameSwitch"))
        find("exposureSwitch").clicked()
        compare(find("frameSwitch"), null, "it makes room")
        const wheel = find("wheel")
        compare(wheel.names.length, 19)
        compare([wheel.names[0], wheel.names[8], wheel.names[9], wheel.names[13]], ["−3", "−⅓", "±0", "+1⅓"])
        compare(wheel.currentIndex, 9)
        wheel.turnTo(13)
        fuzzyCompare(Finder.exposure.stops, 4 / 3, 0.001)
        compare(Finder.exposure.meter, Finder.Automatic)
        compare(Finder.focal, focal, "the lens stays")
        find("exposureHold").clicked()
        compare(Finder.exposure.meter, Finder.Held)

        find("exposureSwitch").clicked()
        compare(wheel.names[0], "18")
        compare(wheel.currentIndex, 2)
        verify(find("exposureSwitch").text.endsWith("+1⅓"), "still said: " + find("exposureSwitch").text)
        find("exposureSwitch").clicked()
        find("exposureZero").clicked()
        find("exposureHold").clicked()
        compare(Finder.exposure, { stops: 0, meter: Finder.Automatic })
        find("exposureSwitch").clicked()
    }

    // Owner, 15.12.2026: the phone's lens is matched by hand with a film camera's.
    function test_the_phones_lens_is_matched() {
        openFinder()
        Finder.ready = true
        const focal = Finder.focal
        findChild(openSheet(0).contentItem, "matchStart").clicked()
        const page = win.pageStack.currentItem
        verify(page.tuning)
        verify(!find("shutter").enabled)
        for (let i = 0; i < 4; i++) {
            find("matchLarger").clicked()
        }
        fuzzyCompare(Finder.scale, 1 / 1.02, 0.0001)
        compare(Finder.focal, focal, "the lens on the wheel stays")
        find("matchCancel").clicked()
        compare(Finder.scale, 1)
        compare(Sucher.scaleValue, 1)

        page.tuning = true
        find("matchSmaller").clicked()
        find("matchDone").clicked()
        verify(!page.tuning)
        fuzzyCompare(Sucher.scaleValue, 1 / 0.995, 0.0001)
        compare(Finder.scale, Sucher.scaleValue)
        const sheet = openSheet(0).contentItem
        findChild(sheet, "matchReset").clicked()
        compare(Finder.scale, 1)
    }

    // On the Pixel 4 on its side the line lay on the picture (15.12.2026): shown whole, nothing may.
    function test_on_its_side_the_words_stand_beside_the_picture() {
        openFinder()
        win.width = 829
        win.height = 338
        const page = win.pageStack.currentItem
        page.placeName = "Rittersaal im Nordflügel der Burg"
        page.contentRect = Qt.rect(100, 0, 450, 338)
        waitForRendering(win.contentItem)
        Finder.reach = 1
        for (const name of ["finderFocal", "finderSaid"]) {
            const text = find(name)
            tryVerify(() => text.mapToItem(find("stage"), text.width, 0).x <= 100, 2000, name + " ends at " + text.mapToItem(find("stage"), text.width, 0).x)
            verify(!text.truncated, text.text)
            verify(text.mapToItem(null, 0, text.height).y <= 338)
        }
    }

    // Left right after the shutter, by any way, the still is kept where it was taken: the location
    // was forgotten before the card was written (review of #186).
    function test_left_at_once_the_still_keeps_its_location() {
        const ways = [() => find("backButton").clicked(), () => find("keptButton").clicked(), () => win.pageStack.goBack(), all => all.clicked()]
        for (const leave of ways) {
            openFinder()
            Finder.ready = true
            Sucher.calls = []
            const all = leave === ways[3] ? findChild(openSheet(1).contentItem, "allSettings") : null
            find("shutter").clicked()
            leave(all)
            tryVerify(() => Sucher.calls.length > 0, 3000)
            compare(Sucher.calls.join(), "keep:still-1.jpg:a-hof")
            tryVerify(() => win.pageStack.currentItem?.objectName !== "finderPage", 2000)
            while (win.pageStack.depth > 1) {
                win.pageStack.pop()
            }
            wait(700)
        }
    }

    // A full phone: who was leaving stays and reads it (review of #187).
    function test_left_at_once_a_lost_still_is_told() {
        openFinder()
        Finder.ready = true
        Platform.still = ""
        find("shutter").clicked()
        find("backButton").clicked()
        tryVerify(() => Platform.kept !== null, 3000)
        wait(300)
        compare(win.pageStack.currentItem.objectName, "finderPage")
        verify(find("finderSaid").text.startsWith("!"), find("finderSaid").text)
        find("backButton").clicked()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["sucher/PlacePage"], 2000)
    }

    // Opened from the stills without a location, "BILDER" leads back to them.
    function test_the_stills_without_a_location_are_one_tap_back() {
        openHome()
        win.pageStack.currentItem.push("PlacePage", { place: "", placeName: "Ohne Drehort" })
        tryVerify(() => win.pageStack.currentItem === win.pages.items["sucher/PlacePage"], 2000)
        const depth = win.pageStack.depth
        win.pageStack.currentItem.footer.mainAction.trigger()
        tryCompare(win.pageStack.currentItem, "objectName", "finderPage", 2000)
        find("keptButton").clicked()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["sucher/PlacePage"], 2000)
        compare(win.pageStack.depth, depth)
    }

    // Filled, the picture is larger than the window, and the still takes all of it: the preview
    // must be drawn there too, or the still has black edges (review of #186: 94 of 581 px each).
    function test_filled_the_preview_is_drawn_as_far_as_the_still_reaches() {
        openFinder()
        const page = win.pageStack.currentItem
        const stage = find("stage")
        const preview = find("finderPreview")
        for (const fill of [false, true]) {
            Sucher.lookValue = { frame_on: false, frame_ratio: 2.39, fill: fill }
            page.read()
            waitForRendering(win.contentItem)
            // A 3:4 picture shown whole in the middle of the stage.
            const wide = Math.min(stage.width, stage.height * 3 / 4)
            page.contentRect = Qt.rect((stage.width - wide) / 2, (stage.height - wide * 4 / 3) / 2, wide, wide * 4 / 3)
            const cut = page.crop()
            const drawn = preview.mapToItem(stage, page.contentRect)
            for (const side of ["x", "y", "width", "height"]) {
                fuzzyCompare(cut[side], drawn[side], 0.5, "filled " + fill + ", " + side)
            }
            compare(cut.width >= stage.width - 0.5 && cut.height >= stage.height - 0.5, fill, "covers the stage only when filled")
        }
    }

    // Owner, 15.12.2026: frame and LUT are the Sucher's own; Licht keeps its.
    function test_the_lut_is_the_suchers_own() {
        Light.lutsValue = [{ id: "l1", name: "Show", input: "logc3" }]
        Light.chainValue = { strip: "/nowhere/l1.ppm", size: 33, matrix: [1, 0, 0, 0, 1, 0, 0, 0, 1], encode: "logc3" }
        const light = JSON.stringify(Light.lookValue)
        Shell.homeProjects = [{ id: "p1", name: "Nachtwache", days: [], takes: 0 }]
        openFinder()
        findChild(openSheet(2).contentItem, "lutItem").clicked()
        compare(Sucher.lookValue.lut, "l1")
        compare(win.pageStack.currentItem.lutName, "Show")

        findChild(findChild(win, "viewSheet").contentItem, "allSettings").clicked()
        tryVerify(() => win.pageStack.currentItem.section === "sucher", 2000)
        const page = win.pageStack.currentItem
        tryVerify(() => findChild(page, "lutItem")?.visible, 3000)
        findChild(page, "lutItem").clicked()
        compare(JSON.stringify(Light.lookValue), light, "Licht's look is untouched")

        // Removed in Licht since: the Sucher shows none.
        Light.lutsValue = []
        page.back()
        tryCompare(win.pageStack.currentItem, "objectName", "finderPage", 2000)
        compare(win.pageStack.currentItem.lutName, "")
        compare(win.pageStack.currentItem.chain, null)
    }

    function test_out_of_reach_is_said() {
        openFinder()
        const before = find("finderSaid").text
        Finder.reach = 2
        verify(find("finderSaid").text.startsWith("! "))
        Finder.reach = 0
        compare(find("finderSaid").text, before)
    }

    // The shutter keeps the frame's inside with a line under it, at the place.
    function test_the_shutter_keeps_the_frame_at_the_place() {
        openFinder()
        verify(!find("shutter").enabled, "no shutter before a picture")
        Finder.ready = true
        find("shutter").clicked()
        const card = findChild(win, "stillCard")
        verify(card, "the card is made")
        const cut = findChild(card, "stillCut")
        fuzzyCompare(cut.width / cut.height, 2.39, 0.02, "the frame's inside")
        compare(cut.sourceRect.width, cut.width)
        compare(findChild(card, "stillTitle").text, "35 mm")
        compare(findChild(card, "stillPlace").text, "a-hof")
        verify(findChild(card, "stillLine").y >= cut.height, "nothing lies on the picture")
        tryVerify(() => Sucher.calls.indexOf("keep:still-1.jpg:a-hof") >= 0, 3000)
        tryVerify(() => findChild(win, "stillCard") === null, 2000, "the card is gone")
        verify(find("shutter").enabled)
    }

    // Audit 15.12.2026: "Position" was offered for the line, but the page never gave one.
    function test_a_still_is_told_where_it_was_taken() {
        Sucher.fieldsValue = Sucher.fieldsValue.concat([{ key: "position", name: "Position", shown: true }])
        openFinder()
        verify(Position.following, "fresh while the camera shows")
        Finder.ready = true
        Position.fix = { lat: 50.97, lon: 10.3 }
        find("shutter").clicked()
        tryVerify(() => Sucher.calls.indexOf("keep:still-1.jpg:a-hof") >= 0, 3000)
        compare(Sucher.keptAt, [50.97, 10.3])

        win.pageStack.pop()
        tryVerify(() => !Position.following, 2000, "not while other pages show")
    }

    // Pixel 4, 16.12.2026: followed, and asked for, with the line not showing it.
    function test_the_position_is_left_alone_unless_shown() {
        Sucher.fieldsValue = Sucher.fieldsValue.concat([{ key: "position", name: "Position", shown: false }])
        Position.fix = { lat: 50.97, lon: 10.3 }
        openFinder()
        verify(!Position.following, "not followed")
        Finder.ready = true
        find("shutter").clicked()
        tryVerify(() => Sucher.calls.indexOf("keep:still-1.jpg:a-hof") >= 0, 3000)
        verify(isNaN(Sucher.keptAt[0]), "not told")
    }

    function test_the_position_is_asked_for_once_it_is_chosen() {
        Sucher.fieldsValue = Sucher.fieldsValue.concat([{ key: "position", name: "Position", shown: false }])
        openCamera()
        const sheet = openSheet(4)
        const part = name => findChild(sheet.contentItem, name)
        tryVerify(() => part("foot_position") !== null, 2000)
        part("foot_place").clicked()
        compare(Position.asked, 0)

        Position.granted = false
        tryVerify(() => part("foot_position") !== null, 2000)
        part("foot_position").clicked()
        compare(Position.asked, 1)
        tryVerify(() => part("positionRefused").visible, 1000, "a refusal is said")
        part("foot_position").clicked()
        tryVerify(() => !part("positionRefused").visible, 1000, "of no interest once it is not shown")
    }

    // Review of #208: allowed once only, or a new phone with the old choice: every still lacked it.
    function test_a_position_shown_is_asked_for_as_the_camera_opens() {
        Sucher.fieldsValue = Sucher.fieldsValue.concat([{ key: "position", name: "Position", shown: true }])
        Position.granted = false
        openFinder()
        compare(Position.asked, 0, "the camera's own question first")
        Finder.ready = true
        compare(Position.asked, 1)
        compare(win.pageStack.currentItem.answer, "! ui.sucher.position_off", "and a refusal is said")
        Finder.ready = false
        Finder.ready = true
        compare(Position.asked, 1, "once per opening")
    }

    // A still the phone could not write is said, not lost silently (review #181).
    function test_a_still_not_written_is_said() {
        openFinder()
        Finder.ready = true
        Platform.still = ""
        find("shutter").clicked()
        tryVerify(() => Platform.kept !== null, 2000)
        tryVerify(() => find("finderSaid").text.startsWith("!"), 2000, "the warning shows")
        verify(Sucher.calls.every(c => !c.startsWith("keep:")), "nothing kept")
    }

    function test_a_still_is_named_and_removed() {
        openHome()
        win.pageStack.currentItem.push("PlacePage", { place: "a-hof", placeName: "Burghof" })
        tryVerify(() => find("placeStill") !== null, 2000)
        find("placeStill").clicked()
        tryVerify(() => find("stillName") !== null && find("stillName").text === "Tor", 2000)
        const name = find("stillName")
        name.text = "x"
        name.textEdited()
        tryVerify(() => Sucher.calls.indexOf("name:s1:x") >= 0, 2000, JSON.stringify(Sucher.calls))
        find("stillRemove").clicked()
        verify(!Sucher.calls.includes("remove:s1"), "asked first")
        find("stillRemoveAsk").accepted()
        verify(Sucher.calls.includes("remove:s1"))
        tryVerify(() => win.pageStack.currentItem.objectName !== "stillPage", 2000)
    }

    // A reread after its own save must not undo what is still being typed (review #181).
    function test_typing_survives_a_reread() {
        openHome()
        win.pageStack.currentItem.push("PlacePage", { place: "a-hof", placeName: "Burghof" })
        tryVerify(() => find("placeStill") !== null, 2000)
        find("placeStill").clicked()
        tryVerify(() => find("stillName") !== null && find("stillName").text === "Tor", 2000)
        const name = find("stillName")
        name.forceActiveFocus()
        name.text = "Burg "
        name.textEdited()
        tryVerify(() => Sucher.calls.indexOf("name:s1:Burg ") >= 0, 2000, JSON.stringify(Sucher.calls))

        // The session keeps the name trimmed and the bridge says it changed.
        const still = Sucher.stillsValue["a-hof"][0]
        still.name = "Burg"
        Sucher.stillsValue = ({ "a-hof": [still] })
        Shell.bump()
        wait(200)
        verify(name.activeFocus, "still typing")
        compare(name.text, "Burg ", "the typed text stays")
    }
}
