import QtQuick
import QtQml

// NF-08 measurement: `timing <what> <ms>` in the log, from a tap to the second frame the window
// swaps after it: the first may have been drawn before the change (threaded render loop), so a
// value is at most one frame too long, never too short. No rules, no data. One instance in Main.qml,
// reached as `window.timing` (absent in a bare test window: call it with `?.`).
//
//   tap ─► begin("tab:1") ─► the view changes ─► frameSwapped ─► "timing tab:1 87"
//
// On the phone: `adb logcat | grep "timing "` (scripts/measure-android.sh).
QtObject {
    id: timing

    // The window whose frames end a measurement.
    // A QtObject, so the window of a test (a QQuickView) can stand in.
    required property QtObject window

    // Each result, as it is logged.
    signal measured(string what, int ms)

    // what -> {start: ms since the epoch, frames: frames swapped since}.
    readonly property var pending: ({})
    property int open: 0

    readonly property LoggingCategory category: LoggingCategory {
        name: "companion.timing"
        defaultLogLevel: LoggingCategory.Info
    }

    // Starts a measurement; `since` is an earlier start (ms since the epoch), e.g. the process'.
    // Asks for frames, so it ends also when the tap changed nothing that draws.
    function begin(what, since) {
        if (!(what in timing.pending)) {
            timing.open++
        }
        timing.pending[what] = { start: since !== undefined ? since : Date.now(), frames: 0 }
        timing.window.update()
    }

    // Drops a measurement whose tap pushed nothing: no line.
    function cancel(what) {
        if (what in timing.pending) {
            delete timing.pending[what]
            timing.open--
        }
    }

    // Logs the time since `begin(what)` as `timing <what>:<label> <ms>`; nothing if not running.
    function lap(what, label) {
        const entry = timing.pending[what]
        if (!entry) {
            return
        }
        console.info(timing.category, "timing", what + ":" + label, Date.now() - entry.start)
    }

    readonly property Connections frames: Connections {
        target: timing.window
        enabled: timing.open > 0

        function onFrameSwapped() {
            const now = Date.now()
            for (const what in timing.pending) {
                const entry = timing.pending[what]
                entry.frames++
                if (entry.frames < 2) {
                    console.info(timing.category, "timing", what + ":frame1", now - entry.start)
                    continue
                }
                console.info(timing.category, "timing", what, now - entry.start)
                timing.measured(what, now - entry.start)
                delete timing.pending[what]
                timing.open--
            }
            if (timing.open > 0) {
                timing.window.update()
            }
        }
    }
}
