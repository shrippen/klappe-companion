import QtQuick
import QtQuick.Window
import QtTest
import Companion.Bridge

// QA Q1-01, Q1-04: ‹ and › show the neighbour takes of the day, the number is changed by a tap
// on it, and an earlier take points to the last one.
TestCase {
    name: "TakeBrowse"
    width: 420
    height: 800
    when: windowShown

    // A window of its own: the test case is not shown, so nothing in it would count as visible.
    Window {
        id: stage

        width: 420
        height: 800
        visible: true
    }

    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property string takeId: "t2"
            property string shownTake: takeId
            property int batch: 0

            function change(work) { work() }
        }
    }

    function view(id, take, previous, next, last) {
        return JSON.stringify({
            id: id, day_id: "day-1", slate: { picture: "12", setup: "3", take: take, label: "12/3 T" + take },
            time: "2026-12-03T10:00:00+01:00", previous: previous, next: next, last: last,
            setup_id: "s1", fields: [], setup_fields: [], shot: null, splat: null,
            incomplete: false, changed_count: 0, warnings: []
        })
    }

    function cleanup() {
        Vfx.takeViewJson = "null"
        Vfx.slateSet = null
    }

    function makePane(json, takeId) {
        Vfx.takeViewJson = json
        const start = createTemporaryObject(starter, this, { takeId: takeId })
        const comp = Qt.createComponent("../qml/vfx/TakePane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const pane = createTemporaryObject(comp, stage.contentItem, { start: start, width: 420, height: 800 })
        verify(pane, "pane")
        pane.active = true
        tryVerify(() => pane.view !== null, 2000)

        return pane
    }

    // The first text field below `item`.
    function typed(item) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.echoMode !== undefined && child.placeholderText !== undefined) {
                return child
            }
            const found = typed(child)
            if (found) {
                return found
            }
        }
        return null
    }

    function test_the_arrows_open_the_neighbours() {
        const pane = makePane(view("t2", 2, "t1", "t3", "t3"), "t2")

        findChild(pane, "takePrevious").clicked()
        compare(pane.start.takeId, "t1")

        findChild(pane, "takeNext").clicked()
        compare(pane.start.takeId, "t3")
        compare(Vfx.slateSet, null, "browsing renumbers nothing")
    }

    function test_the_first_take_has_no_way_back() {
        const pane = makePane(view("t1", 1, null, "t2", "t3"), "t1")

        verify(!findChild(pane, "takePrevious").tappable)
        verify(findChild(pane, "takeNext").tappable)
    }

    function test_the_last_take_has_no_way_on() {
        const pane = makePane(view("t3", 3, "t2", null, null), "t3")

        verify(findChild(pane, "takePrevious").tappable)
        verify(!findChild(pane, "takeNext").tappable)
    }

    // The number is the button that renumbers: 48 dp each way, like the arrows (NF-04).
    function test_the_number_is_big_enough_to_tap() {
        const pane = makePane(view("t2", 2, "t1", "t3", "t3"), "t2")
        const number = findChild(pane, "takeNumber")
        const arrow = findChild(pane, "takeNext")

        verify(number.width >= arrow.width, number.width + " < " + arrow.width)
        verify(number.height >= arrow.height, number.height + " < " + arrow.height)
    }

    function test_a_tap_on_the_number_asks_and_renumbers() {
        const pane = makePane(view("t2", 2, "t1", "t3", "t3"), "t2")
        const asking = findChild(pane, "numberDialog")

        stage.requestActivate()
        mouseClick(findChild(pane, "takeNumber"))

        // The dialog is made at the tap.
        tryVerify(() => asking.dialog && asking.dialog.opened, 2000)
        const dialog = asking.dialog
        compare(dialog.name, "2", "prefilled")
        tryVerify(() => typed(dialog.contentItem).activeFocus, 2000, "the field has the cursor")
        dialog.name = "7"
        dialog.accept()
        compare(Vfx.slateSet.id, "t2")
        compare(Vfx.slateSet.take, 7)
    }

    function test_an_earlier_take_shows_the_strip_to_the_last() {
        const pane = makePane(view("t1", 1, null, "t2", "t3"), "t1")
        const strip = findChild(pane, "earlierStrip")

        verify(strip.visible)
        strip.clicked()

        compare(pane.start.takeId, "t3")
    }

    function test_the_last_take_has_no_strip() {
        const pane = makePane(view("t3", 3, "t2", null, null), "t3")

        verify(!findChild(pane, "earlierStrip").visible)
    }
}
