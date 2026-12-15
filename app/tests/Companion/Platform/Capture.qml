pragma Singleton
import QtQuick

// Test double of the platform's `Capture` (QML tests): no camera, no microphone. The tests set
// `canCapture`, `cameraReady`, `recording` and emit the signals themselves; the calls are counted.
QtObject {
    id: capture

    property bool canCapture: true
    property bool recording: false
    property int seconds: 0
    // Whom the running note is for (opaque), as the platform keeps it.
    property string voiceOwner: ""
    readonly property int voiceMaxSeconds: 120
    // The camera page makes its VideoOutput if this is true; that hangs offscreen, so it is false.
    readonly property bool hasPreview: false
    property bool cameraReady: false
    property var videoSink: null
    // The key of why the camera fails; empty while it works.
    property string error: ""

    property real zoom: 1
    property real zoomMin: 1
    property real zoomMax: 1

    // What the pages asked for, in order.
    property var calls: []

    signal photoTaken(string file, string meta, string owner, int request)
    signal voiceTaken(string file, string owner)
    signal photoLost(string owner)
    signal failed(string key)

    function openCamera(owner) { capture.calls = capture.calls.concat(["openCamera:" + owner]) }
    function openFinder() { capture.calls = capture.calls.concat(["openFinder"]) }
    function closeCamera() { capture.calls = capture.calls.concat(["closeCamera"]) }
    function setZoom(z) {
        capture.calls = capture.calls.concat(["setZoom:" + z])
        capture.zoom = Math.min(Math.max(z, capture.zoomMin), capture.zoomMax)
    }
    // The number the platform gives each capture.
    property int requests: 0
    function takePhoto() {
        capture.calls = capture.calls.concat(["takePhoto"])
        capture.requests++
        return capture.requests
    }
    // True: the permission is still being asked, the recording has not begun.
    property bool starting: false
    function startVoice(owner) {
        capture.calls = capture.calls.concat(["startVoice:" + owner])
        if (capture.starting) {
            return
        }
        capture.voiceOwner = owner
        capture.recording = true
    }
    function stopVoice() {
        capture.calls = capture.calls.concat(["stopVoice"])
        capture.recording = false
    }
}
