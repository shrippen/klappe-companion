pragma Singleton
import QtQuick

// Test double of the platform's `FixedCamera` (QML tests): no camera. The tests set `locked` and
// `error` and emit the signals themselves; the calls are counted.
QtObject {
    id: camera

    property bool available: true
    readonly property bool hasPreview: false
    property bool locked: false
    property var videoSink: null
    property bool measuring: true
    property string error: ""
    // What the pages asked for, in order.
    property var calls: []
    // The last traces asked for (`setTraces`) and how many were drawn.
    property var traces: ({})
    property int traceNumber: 0

    signal frame(string json)
    signal response(string full, string half)

    function open() { camera.calls = camera.calls.concat(["open"]) }
    function close() { camera.calls = camera.calls.concat(["close"]) }
    function relock() {
        camera.calls = camera.calls.concat(["relock"])
        camera.locked = false
    }
    property real exposure: 0
    function setExposure(stops) { camera.exposure = stops }
    function setTraces(wanted) { camera.traces = wanted }
    function takePicture() { return "wall-1.jpg" }
}
