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
        Sucher.fieldsValue = { top: ["focal"], bottom: ["place"], all: [{ key: "focal", name: "Brennweite" }, { key: "place", name: "Drehort" }] }
        Finder.calls = []
        Finder.ready = false
        Finder.focal = 35
        Finder.reach = 0
        Finder.error = ""
        Finder.available = true
        Finder.kept = null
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

    // A field put in the bottom band leaves the top one.
    function test_a_band_field_moves_between_bands() {
        openHome()
        const chip = find("band_bottom_focal")
        verify(chip)
        chip.clicked()
        compare(Sucher.fieldsValue.bottom.indexOf("focal") >= 0, true)
        compare(Sucher.fieldsValue.top.indexOf("focal"), -1)
    }

    function test_the_finder_opens_the_camera_at_the_place() {
        openFinder()
        verify(Finder.calls.includes("open"))
        compare(find("finderPlace").text, "Burghof")
        compare(Finder.format.width, 24.89)
    }

    function test_a_focal_step_sets_the_focal_length() {
        openFinder()
        find("focal_85").clicked()
        compare(Finder.focal, 85)
        verify(find("focal_85").checked)
        compare(find("finderFocal").text.indexOf("85 mm") === 0, true)
    }

    function test_out_of_reach_is_said() {
        openFinder()
        verify(!find("finderReach").visible)
        Finder.reach = 2
        verify(find("finderReach").visible)
    }

    // The shutter keeps the frame's inside with the bands, at the place.
    function test_the_shutter_keeps_the_frame_at_the_place() {
        openFinder()
        verify(!find("finderShutter").enabled, "no shutter before a picture")
        Finder.ready = true
        find("finderShutter").clicked()
        tryVerify(() => Finder.kept !== null, 2000)
        const crop = Finder.kept.crop
        verify(crop.height < 1, "the 2.39 frame cuts the 4:3 picture")
        compare(Finder.kept.top, "35 mm")
        compare(Finder.kept.bottom, "a-hof")
        tryVerify(() => Sucher.calls.indexOf("keep:still-1.jpg:a-hof") >= 0, 2000)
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
}
