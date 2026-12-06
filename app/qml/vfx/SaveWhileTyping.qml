import QtQuick
import "../shell/data.js" as Data

// The part of an input cell that saves while typing: `typed()` on every key starts a timer,
// `due` fires 0.5 s after the last key, and `settle()` returns who the text was typed for.
// A tap on another splat or take in between must not move typed text there.
Item {
    id: saver

    // Who the value is for, as the field's list names it.
    property string owner: ""
    // No timer while false: the cell saves only when the field is left.
    property bool live: true
    // Who the value was for when the person began to type.
    property string editOwner: ""

    signal due

    function typed() {
        if (editOwner === "") {
            editOwner = owner
        }
        if (live) {
            timer.restart()
        }
    }

    // Stops the timer and ends the input; returns who the text was typed for.
    function settle(): string {
        timer.stop()
        const target = editOwner !== "" ? editOwner : owner
        editOwner = ""
        return target
    }

    Timer {
        id: timer

        interval: Data.SAVE_DELAY_MS
        onTriggered: saver.due()
    }
}
