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
    required property Window window

    // what -> start in ms since the epoch.
    readonly property var pending: ({})
    property int open: 0
    // Frames swapped since the oldest open measurement began.
    property int swapped: 0

    readonly property LoggingCategory category: LoggingCategory {
        name: "companion.timing"
        defaultLogLevel: LoggingCategory.Info
    }

    // Starts a measurement; `since` is an earlier start (ms since the epoch), e.g. the process'.
    function begin(what, since) {
        if (timing.open === 0) {
            timing.swapped = 0
        }
        if (!(what in timing.pending)) {
            timing.open++
        }
        timing.pending[what] = since !== undefined ? since : Date.now()
    }

    readonly property Connections frames: Connections {
        target: timing.window
        enabled: timing.open > 0

        function onFrameSwapped() {
            const now = Date.now()
            timing.swapped++
            if (timing.swapped < 2) {
                return
            }
            for (const what in timing.pending) {
                console.info(timing.category, "timing", what, now - timing.pending[what])
                delete timing.pending[what]
            }
            timing.open = 0
        }
    }
}
