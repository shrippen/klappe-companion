import QtQuick
import QtTest
import "../qml/shell"

// Reread: reads again on a change while the page is visible; while it is hidden, waits and reads
// once when it is shown.
TestCase {
    id: tc
    name: "Reread"
    when: windowShown

    QtObject {
        id: data
        property int revision: 0
        property bool ready: true
    }
    Item {
        id: shown
        visible: true
    }
    Reread {
        id: reread
        page: shown
        source: data
        onReread: tc.count++
    }

    property int count: 0

    function initTestCase() {
        tc.visible = true
    }

    function init() {
        shown.visible = true
        reread.gone = false
        reread.dirty = false
        reread.ready = true
        tc.count = 0
    }

    function test_visible_rereads() {
        data.revision++
        compare(tc.count, 1)
        data.revision++
        compare(tc.count, 2)
    }

    function test_hidden_waits_then_reads_once() {
        shown.visible = false
        data.revision++
        data.revision++
        compare(tc.count, 0)
        shown.visible = true
        compare(tc.count, 1)
        shown.visible = false
        shown.visible = true
        compare(tc.count, 1)
    }

    function test_gone_and_not_ready_read_nothing() {
        reread.gone = true
        data.revision++
        compare(tc.count, 0)
        reread.gone = false
        reread.ready = false
        data.revision++
        compare(tc.count, 0)
    }
}
