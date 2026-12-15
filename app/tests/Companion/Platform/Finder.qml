pragma Singleton
import QtQuick

// Test double of the platform's `Finder` (QML tests): no camera. The tests set `ready`, `focal`,
// `reach` and `error`; the calls are counted.
QtObject {
    id: finder

    enum Reach { Within, TooWide, TooLong }

    property bool available: true
    readonly property bool hasPreview: false
    property bool ready: false
    property real focal: 35
    property int reach: 0
    property var videoSink: null
    property string error: ""
    property var format: ({ width: 0, height: 0 })
    // What the pages asked for, in order.
    property var calls: []
    // What the last `keep` was given.
    property var kept: null
    // The file `keep` writes; "" when the phone could not write it.
    property string file: "still-1.jpg"

    function open() { finder.calls = finder.calls.concat(["open"]) }
    function close() { finder.calls = finder.calls.concat(["close"]) }
    function setFormat(width, height) { finder.format = { width: width, height: height } }
    function setFocal(mm) { finder.focal = mm }
    function keep(image, crop, top, bottom, look) {
        finder.kept = { crop: crop, top: top, bottom: bottom }
        return finder.file
    }
}
