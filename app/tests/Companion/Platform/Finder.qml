pragma Singleton
import QtQuick

// Test double of the platform's `Finder` (QML tests): no camera. The tests set `ready`, `focal`,
// `reach` and `error`; the calls are counted.
QtObject {
    id: finder

    enum Reach { Within, TooWide, TooLong }
    enum Meter { Automatic, Held }

    property real exposureReach: 4
    property var exposure: ({ stops: 0, meter: 0 })

    property bool available: true
    readonly property bool hasPreview: false
    property bool ready: false
    property real focal: 35
    // Asked for: the focal length shown, until the test says otherwise.
    property real wanted: finder.focal
    property int reach: 0
    property real widest: 0
    property real share: 1
    property real frame: 0
    property real scale: 1
    property var videoSink: null
    property string error: ""
    property var format: ({ width: 0, height: 0 })
    // What the pages asked for, in order.
    property var calls: []

    function open() { finder.calls = finder.calls.concat(["open"]) }
    function close() { finder.calls = finder.calls.concat(["close"]) }
    function setFormat(width, height) { finder.format = { width: width, height: height } }
    function setFocal(mm) { finder.focal = mm }
    function setFrame(ratio) { finder.frame = ratio }
    function setExposure(stops, meter) { finder.exposure = { stops: stops, meter: meter } }
    function setScale(scale) { finder.scale = scale }
}
