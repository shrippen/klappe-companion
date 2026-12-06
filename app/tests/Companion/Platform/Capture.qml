pragma Singleton
import QtQuick

// Test double of the platform's `Capture` (QML tests): no camera, no microphone. The tests set
// `canCapture`, `cameraReady`, `recording` and emit the signals themselves; the calls are counted.
QtObject {
    id: capture

    property bool canCapture: true
    property bool recording: false
    property int seconds: 0
    // The camera page makes its VideoOutput if this is true; that hangs offscreen, so it is false.
    readonly property bool hasPreview: false
    property bool cameraReady: false
    property var videoSink: null
    // The key of why the camera fails; empty while it works.
    property string error: ""

    // What the pages asked for, in order.
    property var calls: []

    signal photoTaken(string file, string meta)
    signal voiceTaken(string file)
    signal failed(string key)

    function openCamera() { capture.calls = capture.calls.concat(["openCamera"]) }
    function closeCamera() { capture.calls = capture.calls.concat(["closeCamera"]) }
    function takePhoto() { capture.calls = capture.calls.concat(["takePhoto"]) }
    function startVoice() {
        capture.calls = capture.calls.concat(["startVoice"])
        capture.recording = true
    }
    function stopVoice() {
        capture.calls = capture.calls.concat(["stopVoice"])
        capture.recording = false
    }
}
