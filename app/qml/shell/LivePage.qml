import QtQuick
import Companion.Bridge
import "data.js" as Data
import "exposure.js" as Exposure

// What the pages with a live camera do alike, whatever the picture is for (Licht, Sucher): say what
// became of a tap for a moment, set the exposure by hand on the wheel, change how the picture looks,
// and let nobody leave while a picture is being made. The page brings its `CameraFrame` as `stage`.
ShellPage {
    id: camera

    // The whole window, also where pages stand side by side (`Main.qml`).
    readonly property bool alone: true
    required property CameraFrame stage
    // The module's bridge object, which keeps the look (`look`, `setLook`).
    required property var keeper
    property var look: ({})

    // The shutter was pressed and the picture is being made; no second one meanwhile.
    property bool busy: false

    // What a command answered, for a moment. `badMs` 0: a failure stays until the next word.
    property string answer: ""
    property bool answerBad: false
    property int badMs: 0
    readonly property int keptMs: 2000

    // The exposure by hand: thirds of a stop from the camera's own choice, whether that stands
    // still, and whether the wheel sets it now. They hold until the app is closed; a camera opened
    // anew (another lens, back from the pictures) finds the exposure it holds again.
    property int thirds: 0
    property bool held: false
    property bool exposing: false
    // How far the camera lets itself be set, in stops.
    property real exposureReach: Exposure.MOST / 3
    readonly property var thirdsOffered: Exposure.thirds(camera.exposureReach)
    // The wheel's options while it sets the exposure.
    readonly property var exposureNames: camera.thirdsOffered.map(Exposure.text)
    readonly property var exposureSpoken: camera.thirdsOffered.map(t => Data.fill(Texts.t("ui.camera.exposure_stops"), [Exposure.text(t)]))
    readonly property int exposureIndex: Math.max(0, camera.thirdsOffered.indexOf(camera.thirds))

    // `thirds` or `held` is to reach the camera.
    signal exposed()
    // The session took a changed look: read it again.
    signal lookTaken()

    header: null
    padding: 0

    // The system's back waits for a picture being made, as the button does.
    onBackRequested: event => {
        if (camera.busy) {
            event.accepted = true
            camera.stage.whenWritten(camera.close)
        }
    }

    function tell(text, bad) {
        camera.answer = text
        camera.answerBad = bad
        // A failure that stays does so also when the word before was to go.
        fade.stop()
        if (!bad || camera.badMs > 0) {
            fade.start()
        }
    }

    function expose(key, value) {
        camera[key] = value
        camera.exposed()
    }

    // A switch or the sheet behind the gear changed the look: saved at once, shown if it was taken.
    function change(key, value) {
        const next = Object.assign({}, camera.look)
        next[key] = value
        if (camera.keeper.setLook(JSON.stringify(next))) {
            camera.lookTaken()
        }
    }

    // A switch beside the picture: the exposure's, or one of the look.
    function switched(key, value) {
        if (["exposing", "thirds", "held"].includes(key)) {
            camera.expose(key, value)
            return
        }
        camera.change(key, value)
    }

    // All settings, at the module's tab, in place of the camera, which stops meanwhile; back opens
    // `name` again.
    function openSettings(section, name, props) {
        camera.stage.whenWritten(() => camera.swap("shell/SettingsPage", { section: section, returnTo: { name: name, props: props } }))
    }

    Timer {
        id: fade

        interval: camera.answerBad ? camera.badMs : camera.keptMs
        onTriggered: camera.answer = ""
    }
}
