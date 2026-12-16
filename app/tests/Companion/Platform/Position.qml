pragma Singleton
import QtQuick

// Test double of the platform's `Position`: a position as the test sets it, and a person who answers
// the question for the permission at once.
QtObject {
    id: position

    property bool available: true
    property bool following: false
    // `{lat, lon}`, or empty.
    property var fix: ({})
    property bool granted: true
    property int asked: 0

    signal answered(bool granted)

    function ask() {
        position.asked += 1
        position.answered(position.granted)
    }
    function last() { return position.granted ? position.fix : ({}) }
}
