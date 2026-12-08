import QtQuick
import QtTest
import "../qml/shell"

// Timing (NF-08): every measurement ends, also when the window has nothing to draw after the
// tap, and one left alone never makes the next one wrong.
TestCase {
    id: tc
    name: "Timing"
    when: windowShown

    Timing {
        id: timing
        window: null
    }
    SignalSpy {
        id: spy
        target: timing
        signalName: "measured"
    }

    function initTestCase() {
        timing.window = tc.Window.window
    }

    function test_a_tap_with_nothing_to_draw_still_ends() {
        wait(100)
        spy.clear()

        timing.begin("idle")

        tryCompare(spy, "count", 1, 2000, "the measurement of an idle window ended")
        compare(spy.signalArguments[0][0], "idle")
    }

    function test_two_taps_are_measured_apart() {
        wait(100)
        spy.clear()

        timing.begin("first")
        tryCompare(spy, "count", 1, 2000)
        wait(500)
        timing.begin("second")
        tryCompare(spy, "count", 2, 2000)

        compare(spy.signalArguments[1][0], "second")
        verify(spy.signalArguments[1][1] < 400, "the second counts from its own tap")
    }
}
