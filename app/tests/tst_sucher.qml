import QtQuick
import QtTest
import QtQuick.Controls
import Companion.Bridge
import Companion.Platform
import Kante

// The Sucher module (E-30): its tile, the camera format and bands, the locations, the viewfinder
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
        Light.lookValue = { frame_on: true, frame_ratio: 2.39 }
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
    function openHome() {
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
        tryVerify(() => win.pageStack.currentItem === win.pages.items["sucher/HomePage"], 2000)
    }

    function openFinder() {
        openHome()
        win.pageStack.currentItem.find("a-hof", "Burghof")
        tryCompare(win.pageStack.currentItem, "objectName", "finderPage", 2000)
        waitForRendering(win.contentItem)
    }

    function test_without_a_project_it_says_so() {
        Sucher.project = false
        openHome()
        verify(find("sucherNoProject").visible)
        verify(!win.pageStack.currentItem.footer.mainAction.enabled, "no viewfinder without a project")
    }

    function test_the_locations_and_their_counts_show() {
        openHome()
        const page = win.pageStack.currentItem
        tryVerify(() => page.places.length === 1, 2000)
        compare(page.counts["a-hof"], 1)
    }

    // What the line under a still says is chosen field by field.
    function test_a_field_of_the_line_is_turned_on_and_off() {
        openHome()
        tryVerify(() => find("foot_place") !== null, 2000)
        find("foot_place").clicked()
        compare(Sucher.calls.join(), 'fields:["format","place"]')
        find("foot_format").clicked()
        compare(Sucher.fieldsValue.filter(f => f.shown).map(f => f.key).join(), "place")
    }

    function test_the_finder_opens_the_camera_at_the_place() {
        openFinder()
        verify(Finder.calls.includes("open"))
        compare(find("finderPlace").text, "Burghof")
        compare(Finder.format.width, 24.89)
    }

    function test_a_focal_step_sets_the_focal_length() {
        Shell.templates = { "ui.sucher.focal": "%1 mm · %2" }
        openFinder()
        find("focal_85").clicked()
        compare(Finder.focal, 85)
        verify(find("focal_85").checked)
        compare(find("finderFocal").text.indexOf("85 mm") === 0, true)

        // In tenths, as the still's band says it.
        Finder.focal = 35.44
        compare(find("finderFocal").text.indexOf("35,4 mm") === 0, true, find("finderFocal").text)
        Shell.templates = {}
    }

    function test_out_of_reach_is_said() {
        openFinder()
        verify(!find("finderReach").visible)
        Finder.reach = 2
        verify(find("finderReach").visible)
    }

    // The shutter keeps the frame's inside with a line under it, at the place.
    function test_the_shutter_keeps_the_frame_at_the_place() {
        openFinder()
        verify(!find("finderShutter").enabled, "no shutter before a picture")
        Finder.ready = true
        find("finderShutter").clicked()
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
        verify(find("finderShutter").enabled)
    }

    // A still the phone could not write is said, not lost silently (review #181).
    function test_a_still_not_written_is_said() {
        openFinder()
        Finder.ready = true
        Platform.still = ""
        find("finderShutter").clicked()
        tryVerify(() => Platform.kept !== null, 2000)
        tryVerify(() => win.pageStack.currentItem.lost?.shown === true, 2000, "the warning shows")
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
