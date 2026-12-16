import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform

// Main.qml joins the two bridge objects: a change of a module counts the one revision, and the
// error bar shows the failure of whichever object failed last.
TestCase {
    name: "ErrorBar"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        Platform.secrets = {}
        Platform.slow = false
        Platform.pending = []
        Shell.startKey = ""
        Shell.error = ""
        Vfx.error = ""
        start()
    }

    function start() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.settled, 15000)
    }

    // A failure as the bridge makes it: the property, and the signal for every failed command.
    function fail(object, key) {
        object.error = key
        object.failed(key)
    }

    function shown(key) {
        return win.footer.visible && win.failKey === key
    }

    function test_a_change_of_a_module_counts_the_revision() {
        const before = Shell.revision

        Vfx.changed()

        compare(Shell.revision, before + 1)
    }

    function test_a_failure_of_the_module_shows() {
        fail(Vfx, "ui.error.gone")

        verify(shown("ui.error.gone"))
    }

    function test_a_failure_of_the_shell_shows() {
        fail(Shell, "ui.error.network")

        verify(shown("ui.error.network"))
    }

    // The bar belongs to the object whose failure it shows: the other one succeeding leaves it.
    function test_a_success_of_the_other_object_keeps_the_failure() {
        fail(Vfx, "ui.error.gone")
        fail(Shell, "ui.error.network")

        Vfx.error = ""

        verify(shown("ui.error.network"))
    }

    function test_a_success_of_the_failing_object_clears_it() {
        fail(Shell, "ui.error.network")

        Shell.error = ""

        verify(!win.footer.visible)
    }

    function test_a_success_of_the_module_clears_its_failure() {
        fail(Vfx, "ui.error.gone")

        Vfx.error = ""

        verify(!win.footer.visible)
    }

    // The bar swiped away shows again on the next failure, also the same one.
    function test_a_failure_shows_again_after_the_bar_was_dismissed() {
        fail(Vfx, "ui.error.gone")
        win.errorSeen = true
        verify(!win.footer.visible)

        fail(Vfx, "ui.error.gone")

        verify(shown("ui.error.gone"))
    }

    // Review of #158: once dismissed it came back when another object's failure was solved.
    function test_a_dismissed_failure_does_not_come_back() {
        fail(Vfx, "ui.error.gone")
        findChild(win.footer, "failure").dismissed()
        fail(Shell, "ui.error.network")

        Shell.error = ""

        verify(!win.footer.visible)
    }

    // Review of #158: the lost photo was still told after the next one had come.
    function test_the_next_photo_clears_the_lost_one() {
        Capture.photoLost("vfx:t1")
        verify(shown("ui.error.photo_lost"))

        Capture.photoTaken("photo.jpg", "{}", "vfx:t1", 2)

        verify(!win.footer.visible)
    }

    function test_a_second_lost_photo_is_told_again() {
        Capture.photoLost("vfx:t1")
        findChild(win.footer, "failure").dismissed()
        verify(!win.footer.visible)

        Capture.photoLost("vfx:t1")

        verify(shown("ui.error.photo_lost"))
    }

    // The failure the module covered is still there when the module succeeds again.
    function test_the_module_succeeding_shows_the_shells_failure_again() {
        fail(Shell, "ui.error.network")
        fail(Vfx, "ui.error.gone")

        Vfx.error = ""

        verify(shown("ui.error.network"))
    }

    // LF-63: a removed project (Shell) and a removed entry (Vfx) both offer the undo, and
    // its action restores through Shell with the delete's project, kind and key.
    function test_a_delete_of_either_object_offers_the_undo() {
        const toast = findChild(win.overlay, "undoToast")
        verify(toast !== null)

        Shell.restored = []
        Shell.removed("p1", "project", "p1", "Projekt")
        compare(win.undo, { project: "p1", kind: "project", key: "p1" })
        toast.actionTriggered()
        compare(Shell.restored, ["p1", "project", "p1"])

        Shell.restored = []
        Vfx.removed("p2", "take", "t1", "Take")
        compare(win.undo, { project: "p2", kind: "take", key: "t1" })
        toast.actionTriggered()
        compare(Shell.restored, ["p2", "take", "t1"])
    }

    // Seen on the Pixel 4: "Rückgängig" lay on the button of the Sucher's thumb bar.
    function test_the_undo_lies_above_the_thumb_bar() {
        const toast = findChild(win.overlay, "undoToast")
        win.showPage("sucher/ListPage", {})
        const bar = win.pageStack.currentItem.footer
        tryVerify(() => bar.visible && bar.height > 0, 5000)

        Shell.removed("p1", "still", "s1", "Bild")

        const bottom = () => toast.mapToItem(null, 0, toast.height).y
        const edge = bar.mapToItem(null, 0, 0).y
        tryVerify(() => bottom() <= edge && bottom() > edge - bar.height, 2000, `${bottom()} for ${edge}`)
    }

    // Review of #218: the camera opened within the ten seconds, the message lay on its buttons.
    function test_the_undo_goes_as_a_camera_opens() {
        const toast = findChild(win.overlay, "undoToast")
        Shell.removed("p1", "still", "s1", "Bild")
        verify(toast.shown)

        win.showPage("sucher/FinderPage", {})

        tryVerify(() => !toast.shown, 2000)
    }
}
