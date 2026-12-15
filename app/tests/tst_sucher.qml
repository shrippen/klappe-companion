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
        Finder.error = ""
        Finder.available = true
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
        const sheet = openSheet(0)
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
        findChild(openSheet(0).contentItem, "allSettings").clicked()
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
        findChild(openSheet(0).contentItem, "allSettings").clicked()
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
        const sheet = openSheet(3)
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
            const sheet = openSheet(2)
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
            const all = leave === ways[3] ? findChild(openSheet(0).contentItem, "allSettings") : null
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
        findChild(openSheet(1).contentItem, "lutItem").clicked()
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
