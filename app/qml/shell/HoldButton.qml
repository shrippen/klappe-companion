import QtQuick
import Kante
import Companion.Bridge
import Companion.Platform

// A removal among the fields of a page (owner, 15.12.2026): held, it asks; a tap, as one slips in
// while scrolling, only says how, in the button itself. A key and a screen reader cannot hold: they
// ask at once.
KanteButton {
    id: button

    // What it removes: "Take löschen".
    property string what: ""
    // The press is a finger's. A key and a screen reader press it too, without one.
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
    onPressed: button.touched = finger.active
    onPressAndHold: {
        Platform.feel(Platform.Touch.Stop)
        button.held()
    }
    // Not at the click: after a hold Qt sends none for the next press without a finger.
    onReleased: {
        if (!button.touched) {
            button.held()
        }
    }
    onClicked: {
        if (button.touched) {
            told.restart()
        }
    }

    PointHandler { id: finger }
    Timer {
        id: told

        interval: 3000
    }
}
