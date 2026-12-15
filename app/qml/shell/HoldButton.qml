import QtQuick
import Kante
import Companion.Bridge
import Companion.Platform

// A removal among the fields of a page (owner, 15.12.2026): held, it asks; a tap, as one slips in
// while scrolling, only says how, in the button itself. A screen reader or Enter presses without a
// finger and asks at once.
KanteButton {
    id: button

    // What it removes: "Take löschen".
    property string what: ""
    // A finger (or the space key) is on it or just left it: the click that follows is a tap.
    property bool touched: false
    readonly property bool telling: told.running

    signal held()

    emphasis: KanteButton.Emphasis.Quiet
    destructive: true
    // Not by a finger: lifted after the hold, it would take the focus from the question, and the
    // system's back would close the app.
    focusPolicy: Qt.TabFocus
    text: button.telling ? Texts.t("ui.hold_to_delete") : button.what
    Accessible.name: button.what
    onPressed: button.touched = true
    onCanceled: button.touched = false
    onPressAndHold: {
        button.touched = false
        Platform.feel(Platform.Touch.Stop)
        button.held()
    }
    onClicked: {
        if (!button.touched) {
            button.held()
            return
        }
        button.touched = false
        told.restart()
    }

    Timer {
        id: told

        interval: 3000
    }
}
