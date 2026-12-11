import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform

// How the day page answers fingers (QA round 4), in the app's own window against the test double.
TestCase {
    name: "DayHandling"
    width: 420
    height: 800
    when: windowShown

    readonly property var slate: ({ label: "12/1 T1", picture: "12", setup: "1", take: 1 })
    property var win: null
    property var day: null

    function init() {
        const close = { state: "never", text: "" }
        Vfx.dayListJson = JSON.stringify([{ id: "d1", name: "DT01" }])
        Vfx.dayViewJson = JSON.stringify({
            id: "d1", name: "DT01", date: "2026-12-11", incomplete: false, takes: [{ id: "t1", slate: slate, incomplete: false }],
            splats: [], take_count: 1, splat_count: 0, open_count: 0, close: close
        })
        Vfx.takeViewJson = JSON.stringify({
            id: "t1", day_id: "d1", slate: slate, time: "2026-12-11T10:00:00+01:00", time_text: "10:00",
            previous: null, next: null, last: null, setup_id: "s1", fields: [], setup_fields: [], shot: null,
            splat: null, incomplete: false, changed_count: 0, warnings: [], media: []
        })
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.pages.settled, 45000)
        win.showPage("vfx/StartPage", { projectId: "p1", dayId: "d1" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        day = win.pageStack.currentItem
        wait(700)
    }

    function cleanup() {
        Vfx.followers = 0
        Vfx.filledTakes = JSON.stringify({ takes: [] })
        Vfx.takenBack = []
        Vfx.takeViewJson = "null"
        Shell.templates = {}
    }

    function bottomOf(item) {
        return item.mapToItem(null, 0, item.height).y
    }

    // Q4-06: a tap on "Offen" met "Eintragen", which lay over the tabs.
    function test_the_fill_offer_stands_above_the_tabs() {
        Vfx.followers = 3
        const pane = findChild(day, "takePane")
        const tabs = findChild(day, "tabBar")

        pane.offerFill("wb", "t1")
        wait(500)

        verify(bottomOf(pane.fillOffer) <= tabs.mapToItem(null, 0, 0).y, bottomOf(pane.fillOffer))
    }

    // Review of #155: the offer comes as the field is left, while the keyboard still hides the
    // tabs; they come back and lift the main buttons under it.
    function test_the_fill_offer_stays_above_the_main_buttons_after_typing() {
        Vfx.followers = 3
        const pane = findChild(day, "takePane")
        const bar = findChild(day, "mainBar")
        day.typing = true
        wait(200)
        pane.offerFill("wb", "t1")
        wait(300)

        day.typing = false
        wait(500)

        verify(pane.fillOffer.shown)
        const top = bar.mapToItem(null, 0, 0).y
        verify(bottomOf(pane.fillOffer) <= top, bottomOf(pane.fillOffer) + " over " + top)
    }

    // Review of #155: it lay over the next page for up to 10 s.
    function test_what_the_fill_did_goes_with_the_page() {
        Vfx.followers = 3
        Vfx.filledTakes = JSON.stringify({ takes: ["t2"], value: 25 })
        const pane = findChild(day, "takePane")
        pane.offerFill("wb", "t1")
        pane.fillOffer.actionTriggered()
        verify(pane.fillNote.shown)

        win.pageStack.pop()

        tryVerify(() => !pane.fillNote.shown, 1000)
    }

    function test_a_fill_is_told_and_taken_back() {
        Vfx.followers = 3
        Vfx.filledTakes = JSON.stringify({ takes: ["t2", "t3", "t4"], value: 25 })
        Shell.templates = { "ui.take.filled": "In %1 Takes eingetragen" }
        const pane = findChild(day, "takePane")
        pane.offerFill("wb", "t1")
        const place = bottomOf(pane.fillOffer)

        pane.fillOffer.actionTriggered()

        const told = findChild(win.overlay, "filledToast")
        compare(bottomOf(told), place, "where the question stood")
        verify(told && told.shown, "what the fill did")
        compare(told.text, "In 3 Takes eingetragen")
        told.actionTriggered()
        compare(Vfx.takenBack, ["wb", Vfx.filledTakes])
    }

    // Seen on the Pixel 4: the toasts slid through the page as it opened and got its width.
    function test_no_toast_before_there_is_something_to_say() {
        const pane = findChild(day, "takePane")
        const told = pane.fillNote
        let seen = false
        const look = () => { seen = seen || (told?.visible ?? false) || pane.fillOffer.visible }
        pane.width = 300

        for (let i = 0; i < 20; i++) {
            look()
            wait(20)
        }

        verify(!seen)
    }

    // Q4-11: the menu opened at the left, over the title.
    function test_the_menu_opens_below_its_button() {
        const button = findChild(day, "moreButton")

        button.clicked()

        const menu = findChild(win, "moreMenu") ?? findMenu(day)
        tryVerify(() => menu.opened, 2000)
        const at = menu.contentItem.mapToItem(null, 0, 0)
        verify(at.y >= bottomOf(button) - 1, "below: " + at.y)
        verify(at.x + menu.width > win.width - button.width, "at the right: " + at.x)
        menu.close()
    }

    function findMenu(item) {
        for (const child of item.resources.concat(Array.from(item.data))) {
            if (child.item?.objectName === "moreMenu") {
                return child.item
            }
        }
        return null
    }

    // Q4-09: of the page above the keyboard only a strip of the field was left.
    function test_typing_hides_what_is_not_needed() {
        const tabs = findChild(day, "tabBar")
        const fields = findChild(day, "takeFields")
        const before = fields.height

        day.typing = true
        wait(50)

        verify(!tabs.visible)
        verify(fields.height >= before + 100, fields.height + " after " + before)
    }
}
