import QtQuick
import QtTest
import QtQuick.Controls
import Companion.Bridge
import Companion.Platform

// The kept pictures (owner, 15.12.2026): tiles in the overview, swiped one to the next, seen in full
// with zoom, handed on one by one or a location's as a ZIP.
TestCase {
    name: "Gallery"
    width: 420
    height: 800
    when: windowShown

    property var win: null
    // 160 x 90.
    readonly property string picture: new URL(Qt.resolvedUrl("picture.png")).pathname

    function still(id, name) {
        return { id: id, name: name, note: "", place: "a-hof", place_name: "Burghof", file: picture, time: "09:41", focal: "50 mm", format: "Super 35" }
    }

    function init() {
        Shell.homeProjects = []
        Sucher.project = true
        Sucher.calls = []
        Sucher.stillsValue = ({ "a-hof": ["s1", "s2", "s3", "s4", "s5"].map(id => still(id, "Bild " + id)) })
        Platform.shared = []
        Platform.canShare = false
        Sucher.shareFails = false
        Platform.turning = Platform.Turning.Upright
        Light.calls = []
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.settled, 45000)
    }

    function cleanup() {
        Light.homeJson = JSON.stringify({ distance: "", distance_note: "", card: "", checks: [], done: 0, items: [] })
        while (win.pageStack.depth > 1) {
            win.pageStack.pop()
        }
    }

    function find(name) {
        return findChild(win.pageStack.currentItem, name)
    }

    function all(item, name, found) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.objectName === name && child.visible) {
                found.push(child)
            }
            all(child, name, found)
        }
        return found
    }

    function open(name, props) {
        win.pages.open(name, props)
        tryVerify(() => win.pageStack.currentItem === win.pages.items[name], 2000)
        wait(700)
        return win.pageStack.currentItem
    }

    function swipeLeft(item) {
        mouseDrag(item, item.width * 0.8, item.height / 2, -item.width * 0.7, 0)
    }

    // With a finger: the test's mouse puts half a second between two clicks.
    function doubleTap(item, x, y) {
        for (let n = 0; n < 2; n++) {
            touchEvent(item).press(1, item, x, y).commit()
            wait(20)
            touchEvent(item).release(1, item, x, y).commit()
            wait(50)
        }
    }

    function viewer() {
        return findChild(win.Overlay.overlay, "viewerList")
    }

    function test_the_overview_shows_the_newest_of_each_location() {
        const page = open("sucher/ListPage", {})
        const tiles = all(page, "sucherNewest", [])
        compare(tiles.length, 3, "one row on a phone upright")
        tiles[1].clicked()
        tryVerify(() => win.pageStack.currentItem.objectName === "stillPage", 2000)
        compare(win.pageStack.currentItem.stillId, "s2")
    }

    function test_the_tiles_of_a_location_stand_side_by_side() {
        const page = open("sucher/PlacePage", { place: "a-hof", placeName: "Burghof" })
        const tiles = all(page, "placeStill", [])
        compare(tiles.length, 5)
        compare(tiles[0].y, tiles[1].y, "two a row")
        verify(tiles[2].y > tiles[0].y)
        fuzzyCompare(tiles[0].width, tiles[1].width, 1)
        verify(tiles[0].height < 200, "not a picture a screen")
    }

    // Review of #212: names and notes typed on went into an entry another phone had deleted.
    function test_a_still_deleted_on_another_phone_closes_its_page() {
        open("sucher/StillPage", { stillId: "s2" })
        Sucher.stillsValue = ({ "a-hof": [still("s1", "Bild s1")] })

        Shell.bump()

        tryVerify(() => win.pageStack.currentItem.objectName !== "stillPage", 2000)
    }

    // Review of #212: the reread of its own removal closed the page, and the answer to it the one
    // below.
    function test_removing_a_still_goes_back_to_its_location() {
        open("sucher/ListPage", {})
        const place = open("sucher/PlacePage", { place: "a-hof", placeName: "Burghof" })
        open("sucher/StillPage", { stillId: "s2" })

        find("stillRemoveAsk").accepted()

        wait(500)
        compare(win.pageStack.currentItem, place)
    }

    function test_a_still_deleted_elsewhere_closes_its_own_page_only() {
        const place = open("sucher/PlacePage", { place: "a-hof", placeName: "Burghof" })
        const page = open("sucher/StillPage", { stillId: "s2" })
        const ask = find("stillRemoveAsk")
        const above = open("sucher/ListPage", {})
        ask.open()
        Sucher.stillsValue = ({ "a-hof": [still("s1", "Bild s1")] })

        Shell.bump()
        wait(500)
        compare(win.pageStack.currentItem, above)

        win.pageStack.pop()
        tryVerify(() => win.pageStack.currentItem === place, 2000)
        verify(!ask.shown, "nothing left to ask about")
    }

    function test_pictures_still_to_come_are_named_beside_the_zip() {
        const page = open("sucher/PlacePage", { place: "a-hof", placeName: "Burghof" })
        const line = findChild(page, "placeToCome")
        verify(!line.visible)
        const coming = still("s6", "Bild s6")
        coming.file = ""
        Sucher.stillsValue = ({ "a-hof": [still("s1", "Bild s1"), coming] })

        Shell.bump()

        tryVerify(() => line.visible, 2000)
    }

    function test_a_swipe_shows_the_next_and_keeps_what_was_typed() {
        const page = open("sucher/StillPage", { stillId: "s2" })
        const strip = find("pictureStrip")
        tryCompare(strip, "currentIndex", 1, 2000)
        compare(find("pictureCount").text, "2 / 5")
        const name = find("stillName")
        name.forceActiveFocus()
        name.text = "Tor"
        name.textEdited()

        swipeLeft(strip)
        tryCompare(page, "stillId", "s3", 3000)
        verify(Sucher.calls.includes("name:s2:Tor"), JSON.stringify(Sucher.calls))
        verify(!Sucher.calls.some(c => c.startsWith("name:s3")), "not under the next one's")
        compare(name.text, "Bild s3")

        // A reread leaves the strip where it is.
        Shell.bump()
        wait(200)
        compare(strip.currentIndex, 2)
        find("pictureNext").clicked()
        tryCompare(page, "stillId", "s4", 2000)
        compare(strip.currentIndex, 3)
    }

    function test_a_tap_shows_it_in_full_to_zoom_and_swipe() {
        const page = open("sucher/StillPage", { stillId: "s1" })
        mouseClick(find("pictureStrip"))
        tryVerify(() => viewer() && viewer().visible, 2000)
        compare(Platform.turning, Platform.Turning.Free)
        const list = viewer()
        compare([list.width, list.height], [win.width, win.height])
        const shown = () => list.currentItem
        tryVerify(() => findChild(shown(), "zoomPicture").status === Image.Ready, 2000)

        // Whole, it is swiped.
        swipeLeft(list)
        tryCompare(page, "stillId", "s2", 3000)

        // Zoomed, the finger moves it, and never off the window.
        wait(700)
        doubleTap(shown(), 50, list.height / 2)
        verify(shown().zoomed)
        verify(!list.interactive)
        const picture = findChild(shown(), "zoomPicture")
        compare(picture.x, 50 - 50 * shown().zoom, "the point under the finger stays")
        wait(700)
        doubleTap(shown(), 50, list.height / 2)
        verify(!shown().zoomed)
        compare([picture.x, picture.y], [0, 0])
        wait(700)
        doubleTap(shown(), 50, list.height / 2)
        mouseDrag(list, 300, list.height / 2, -100, 0)
        compare(page.stillId, "s2", "no swipe")
        verify(picture.x < 50 - 50 * shown().zoom)
        for (let i = 0; i < 12; i++) {
            mouseDrag(list, 380, list.height / 2, -340, 0)
        }
        fuzzyCompare(picture.x, list.width * (1 - shown().zoom), 1, "its edge at the window's")

        findChild(win.Overlay.overlay, "viewerClose").clicked()
        tryVerify(() => !list.visible || list.count === 0, 2000)
        compare(Platform.turning, Platform.Turning.Upright)
        compare(find("pictureStrip").currentIndex, 1, "the page followed")
    }

    // What the list shows is handed on, also while it still glides to its place.
    function test_a_share_right_after_a_swipe_takes_the_picture_seen() {
        Platform.canShare = true
        const page = open("sucher/StillPage", { stillId: "s1" })
        const strip = find("pictureStrip")
        swipeLeft(strip)
        tryCompare(strip, "currentIndex", 1, 2000)
        verify(strip.moving, "still gliding")
        find("stillShare").handOn()
        compare(Sucher.calls.filter(c => c.startsWith("share:")), ["share:s2"])
        tryVerify(() => !strip.moving, 3000)

        mouseClick(strip)
        tryVerify(() => viewer() && viewer().visible, 2000)
        Sucher.calls = []
        swipeLeft(viewer())
        tryCompare(viewer(), "currentIndex", 2, 2000)
        verify(viewer().moving, "still gliding")
        findChild(win.Overlay.overlay, "viewerShare").clicked()
        compare(Sucher.calls.filter(c => c.startsWith("share:")), ["share:s3"])
        compare(page.stillId, "s3")
    }

    // The page's own note lies under the full view; without a share dialog it saves into a folder.
    function test_the_full_view_says_what_became_of_the_share() {
        open("sucher/StillPage", { stillId: "s1" })
        mouseClick(find("pictureStrip"))
        tryVerify(() => viewer() && viewer().visible, 2000)
        const button = findChild(win.Overlay.overlay, "viewerShare")
        const note = findChild(win.Overlay.overlay, "viewerNote")
        verify(button.visible)
        compare(button.text, Texts.t("ui.save.folder"))
        Platform.canShare = true
        compare(button.text, Texts.t("ui.share"))
        verify(!note.visible)
        Sucher.shareFails = true
        button.clicked()
        verify(note.visible)
        compare(note.text, Texts.t("ui.share.failed"))
        swipeLeft(viewer())
        tryVerify(() => !note.visible, 2000, "of the picture before")
    }

    // Closing emptied the list while it moved: the app crashed (review of 15.12.2026).
    function test_the_full_view_closes_while_it_glides() {
        const page = open("sucher/StillPage", { stillId: "s1" })
        mouseClick(find("pictureStrip"))
        tryVerify(() => viewer() && viewer().visible, 2000)
        swipeLeft(viewer())
        tryCompare(viewer(), "currentIndex", 1, 2000)
        verify(viewer().moving, "still gliding")
        mouseClick(findChild(win.Overlay.overlay, "viewerClose"))
        tryVerify(() => !viewer()?.visible, 2000)
        compare(page.stillId, "s2", "the one seen")
    }

    // "Saved" was of the picture before: it goes when the next is to be saved.
    function test_a_new_save_takes_the_old_note_away() {
        open("sucher/StillPage", { stillId: "s1" })
        const share = find("stillShare")
        share.note = Texts.t("ui.saved")
        share.handOn()
        compare(share.note, "")
    }

    // A sync may bring pictures while the list moves: page and list never show two different ones.
    function test_new_pictures_while_it_glides_keep_page_and_list_together() {
        const page = open("sucher/StillPage", { stillId: "s1" })
        const strip = find("pictureStrip")
        swipeLeft(strip)
        tryCompare(strip, "currentIndex", 1, 2000)
        verify(strip.moving, "still gliding")
        Sucher.stillsValue = Object.assign({}, Sucher.stillsValue, { "a-hof": [still("s0", "Neu")].concat(Sucher.stillsValue["a-hof"]) })
        Shell.bump()
        wait(1500)
        compare(strip.model[strip.currentIndex].id, page.stillId)
    }

    function test_the_choice_of_the_location_is_large_enough() {
        open("sucher/StillPage", { stillId: "s1" })
        verify(find("stillPlace").height >= 48, find("stillPlace").height)
    }

    function test_two_fingers_zoom() {
        open("sucher/StillPage", { stillId: "s1" })
        mouseClick(find("pictureStrip"))
        tryVerify(() => viewer() && viewer().visible, 2000)
        const shown = viewer().currentItem
        const y = shown.height / 2
        const touch = touchEvent(shown)
        touch.press(1, shown, 160, y).press(2, shown, 260, y).commit()
        for (let step = 1; step <= 10; step++) {
            touch.move(1, shown, 160 - 10 * step, y).move(2, shown, 260 + 10 * step, y).commit()
            wait(16)
        }
        touch.release(1, shown, 60, y).release(2, shown, 360, y).commit()
        verify(shown.zoom > 2, "zoom " + shown.zoom)
        compare(win.pageStack.currentItem.stillId, "s1", "no swipe")
    }

    function test_one_and_all_are_handed_on() {
        open("sucher/StillPage", { stillId: "s1" })
        find("stillShare").handOn()
        verify(Sucher.calls.includes("share:s1"))
        win.pageStack.pop()
        const page = open("sucher/PlacePage", { place: "a-hof", placeName: "Burghof" })
        page.footer.endAction.trigger()
        verify(Sucher.calls.includes("sharePlace:a-hof"))
        Sucher.stillsValue = ({})
        Shell.bump()
        tryVerify(() => page.footer.endAction === null, 2000, "nothing to hand on")
    }

    function test_the_monitors_pictures_too() {
        Light.homeJson = JSON.stringify({ distance: "", distance_note: "", card: "", checks: [], done: 0, items: [
            { id: "p1", kind: "picture", name: "Bild 1", time_text: "14:20", said: "ARRI", tier: "good", picture: picture },
            { id: "m1", kind: "wall", name: "Setup 1", time_text: "14:10", said: "84 %", tier: "check", picture: null },
            { id: "p2", kind: "picture", name: "Bild 2", time_text: "14:00", said: "ARRI", tier: "good", picture: picture }] })
        const list = open("licht/ListPage", {})
        compare(all(list, "lightItem", []).length, 3)
        all(list, "lightItem", [])[0].clicked()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["licht/PicturePage"], 2000)
        compare(find("pictureCount").text, "1 / 2", "the wall has its own page")
        find("pictureNext").clicked()
        compare(win.pageStack.currentItem.pictureId, "p2")
        find("pictureShare").handOn()
        verify(Light.calls.includes("share:p2"))
    }
}
