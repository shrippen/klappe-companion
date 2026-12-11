import QtQuick
import QtTest
import Companion.Bridge

// QA Q3-05: a gap filled in on an earlier take is offered to the later takes that copied it.
TestCase {
    name: "FillOffer"
    width: 420
    height: 800
    when: windowShown

    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property string takeId: ""
            property string shownTake: "t1"
            property int batch: 0

            function change(work) { work() }
        }
    }

    function init() {
        Vfx.followers = 0
        Vfx.filled = []
        Vfx.takeViewJson = JSON.stringify({
            id: "t1", day_id: "day-1", slate: { picture: "12", setup: "3", take: 1, label: "12/3 T1" },
            time: "2026-12-03T10:00:00+01:00", previous: null, next: "t2", last: "t3", setup_id: "s1",
            fields: [], setup_fields: [], shot: null, splat: null, incomplete: false, changed_count: 0, warnings: []
        })
    }

    function cleanup() {
        Vfx.takeViewJson = "null"
        Shell.templates = {}
    }

    function makePane() {
        const start = createTemporaryObject(starter, this)
        const comp = Qt.createComponent("../qml/vfx/TakePane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const pane = createTemporaryObject(comp, this, { start: start, width: 420, height: 800 })
        pane.active = true
        tryVerify(() => pane.view !== null, 2000)
        return pane
    }

    function toast(pane) {
        return pane.fillOffer
    }

    function test_two_takes_behind_the_gap_are_offered_and_filled() {
        Vfx.followers = 2
        Shell.templates = { "ui.take.fill_offer": "Auch in die folgenden Takes eintragen? (%1)" }
        const pane = makePane()

        pane.offerFill("fps", "t1")

        const offer = toast(pane)
        verify(offer.shown)
        compare(offer.text, "Auch in die folgenden Takes eintragen? (2)")
        offer.actionTriggered()
        compare(Vfx.filled, ["t1", "fps"])
    }

    function test_no_take_behind_means_no_offer() {
        const pane = makePane()

        pane.offerFill("fps", "t1")

        verify(!toast(pane).shown)
    }

    // Seen on the Pixel 4: the offer was "shown" but had no parent, so nobody saw it.
    function test_the_offer_is_on_screen() {
        Vfx.followers = 2
        const pane = makePane()

        pane.offerFill("fps", "t1")

        const offer = toast(pane)
        verify(offer.parent !== null, "the offer has no parent")
        verify(offer.visible)
        verify(offer.width > 0)
    }

    // A page pushed by url is made before it is in a window (Kirigami); the offer must still reach
    // the screen once the page is shown.
    function test_a_pane_made_outside_a_window_shows_the_offer() {
        Vfx.followers = 2
        const start = createTemporaryObject(starter, this)
        const comp = Qt.createComponent("../qml/vfx/TakePane.qml")
        const pane = createTemporaryObject(comp, null, { start: start, width: 420, height: 800 })
        pane.parent = this
        pane.active = true
        tryVerify(() => pane.view !== null, 2000)

        pane.offerFill("fps", "t1")

        const offer = toast(pane)
        verify(offer.parent !== null, "the offer has no parent")
        verify(offer.visible)
    }

    // Review of #164: a photo deleted and a gap filled in within ten seconds: both have a button,
    // and one lay on the other.
    function test_the_offer_leaves_the_photos_undo_free() {
        Vfx.followers = 2
        const pane = makePane()
        const strip = findChild(pane, "mediaStrip")
        strip.remove({ id: "m1", kind: "photo" })
        verify(strip.undo.shown)

        pane.offerFill("fps", "t1")

        const top = t => t.mapToItem(null, 0, 0).y
        const offer = toast(pane)
        verify(offer.shown && strip.undo.shown)
        verify(top(offer) + offer.height <= top(strip.undo) || top(strip.undo) + strip.undo.height <= top(offer),
            top(offer) + " and " + top(strip.undo))
    }
}
