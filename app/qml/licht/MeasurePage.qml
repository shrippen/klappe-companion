import QtQuick
import QtMultimedia
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data
import "../shell/exposure.js" as Exposure
import "stops.js" as Stops
import "../shell/views.js" as Views

// The monitor: the camera's picture in one analysis view (false colour, picture with frame lines,
// S/W, waveform, vectorscope), chosen on the wheel of `CameraFrame`. One button makes it a meter for
// a greenscreen: the wall's numbers and what is wrong on one line, the grey card, a green shutter
// (owner, 15.12.2026: elsewhere the numbers say nothing). The shutter keeps the
// camera's picture beside the view (`KeptView`), with a greenscreen beside the wall's colours. The
// platform's camera holds its exposure and sends a frame five times a second; the session measures
// it. The window turns with the phone here.
// The module's first page; "BILDER" opens the list of what was kept. Kept by PageCache: each opening
// starts anew (`start`).
ShellPage {
    id: page

    objectName: "measurePage"

    // The whole window, also where pages stand side by side (`Main.qml`).
    readonly property bool alone: true
    // What the thumb bar of the start page asked for: "monitor", "greenscreen", "" for the last one.
    property string wish: ""
    // The issue form for a colour chart (`.github/ISSUE_TEMPLATE/farbtafel.yml`).
    // How a link opens: the browser (a test puts its own).
    property var openLink: url => Qt.openUrlExternally(url)
    readonly property string chartForm: "https://github.com/shrippen/klappe-companion/issues/new?template=farbtafel.yml"
    readonly property int keptMs: 2000
    // So often a failed check of the camera is repeated before it is told.
    readonly property int triesMax: 2
    // The grey card is being measured: a frame to fill, no colours.
    property bool carding: false
    // The last frame, as the bridge takes it, and what it measured (`Light.measure`), null for none.
    property string frame: ""
    property var view: null
    // What the check of the exposure says about the camera (`Light.response`).
    property string cameraNote: ""
    property int tries: 0
    // The camera is this page's: from `start` to `letGo`, never while it waits in PageCache.
    property bool holding: false
    // What a command answered, for a moment or until the next.
    property string answer: ""
    property bool answerBad: false
    // How the views look (`Light.look`): kept on the phone.
    property var look: Data.parse(Light.look()) ?? ({})
    // The bands of the chosen maker's scale (`Light.bands`), [] for the wall's own.
    property var bands: Data.parse(Light.bands()) ?? []
    // The picture view's colour chain (`Light.chain`), null while no LUT is shown.
    property var chain: Data.parse(Light.chain()) ?? null
    readonly property bool greenscreen: page.look.greenscreen ?? false
    // A picture is being made; no second one meanwhile.
    property bool busy: false
    // The exposure by hand, in thirds of a stop from what the camera found, and whether the wheel
    // sets it now. Not for a greenscreen: there the measuring needs the exposure it found.
    property int thirds: 0
    property bool exposing: false
    readonly property var thirdsOffered: Exposure.thirds(Exposure.MOST / 3)
    // The view shown: the one used last.
    readonly property string viewId: Views.named(page.look.view) ? page.look.view : Views.ALL[0].id
    readonly property var traces: {
        const look = page.look
        const mode = look[Views.waveKey(look)] ?? ""
        return {
            wave: page.viewId === "wave" && mode !== "wall" ? mode : "",
            scope: page.viewId === "scope",
            gain: (look.scope_gain ?? false) ? 2 : 1,
            bright: look.scope_bright ?? false,
            turn: page.turn,
            colors: { luma: KanteStyle.stageTextColor, red: KanteStyle.scopeColor("R"), green: KanteStyle.scopeColor("G"), blue: KanteStyle.scopeColor("B") }
        }
    }

    readonly property string note: {
        if (!FixedCamera.available) {
            return Texts.t("ui.light.no_camera")
        }
        if (FixedCamera.error !== "") {
            return Texts.t(FixedCamera.error)
        }
        if (!FixedCamera.locked) {
            return Texts.t("ui.light.locking")
        }
        return page.greenscreen && !page.carding && page.frame !== "" && page.view === null ? Texts.t("ui.light.no_light") : ""
    }
    readonly property bool lying: page.Window.width > page.Window.height
    // How far the sensor's picture is turned for the person: the sensor lies as the phone does on
    // its left side.
    readonly property int turn: {
        const o = Screen.orientation
        if (page.lying) {
            return o === Qt.InvertedLandscapeOrientation ? 180 : 0
        }
        return o === Qt.InvertedPortraitOrientation ? 270 : 90
    }

    folder: "licht/"
    title: Texts.t("ui.light.measure")
    header: null
    padding: 0

    onTracesChanged: page.trace()
    onOpenedChanged: page.opened ? page.start() : page.letGo()
    Component.onDestruction: page.letGo()

    // The system's back waits for a picture being made, as the button does.
    onBackRequested: event => {
        if (page.busy) {
            event.accepted = true
            frame.whenWritten(page.close)
        }
    }

    // The camera starts with the tap that opens the page; its permission is asked then.
    function start() {
        page.holding = true
        page.carding = false
        page.busy = false
        page.answer = ""
        page.cameraNote = ""
        page.tries = 0
        page.frame = ""
        page.view = null
        page.readLook()
        if (page.wish !== "") {
            page.change("greenscreen", page.wish === "greenscreen")
            page.wish = ""
        }
        page.expose("thirds", page.thirds)
        Platform.setTurning(Platform.Turning.Free)
        if (preview.item) {
            FixedCamera.videoSink = preview.item.videoSink
        }
        FixedCamera.open()
        page.trace()
    }

    function letGo() {
        if (page.holding) {
            page.holding = false
            page.exposing = false
            FixedCamera.close()
            Platform.setTurning(Platform.Turning.Upright)
        }
    }

    function trace() {
        if (page.opened) {
            FixedCamera.setTraces(page.traces)
        }
    }

    function readLook() {
        page.look = Data.parse(Light.look()) ?? ({})
        page.bands = Data.parse(Light.bands()) ?? []
        page.chain = Data.parse(Light.chain()) ?? null
    }

    // One setting of the views changed: saved at once, shown if the session took it.
    function change(key, value) {
        const next = Object.assign({}, page.look)
        next[key] = value
        if (Light.setLook(JSON.stringify(next))) {
            page.readLook()
        }
    }

    function expose(key, value) {
        page[key] = value
        FixedCamera.setExposure(page.greenscreen ? 0 : page.thirds / 3)
    }

    function turnGreen(on) {
        page.exposing = false
        page.carding = false
        page.answer = ""
        page.view = null
        page.change("greenscreen", on)
        page.expose("thirds", page.thirds)
        if (page.thirds !== 0) {
            page.frame = ""         // made with the exposure by hand: the wall waits for the next
        }
        page.measure()
    }

    // The wall in the last frame; nothing to say of a plain picture.
    // While a picture is made the numbers stand still: it says what is kept.
    function measure() {
        if (!page.busy && page.greenscreen && !page.carding && page.frame !== "") {
            page.view = Data.parse(Light.measure(page.frame))
        }
    }

    function tell(text, bad) {
        page.answer = text
        page.answerBad = bad
        // A failure stays, also when the word before was to go.
        fade.stop()
        if (!bad) {
            fade.start()
        }
    }

    function card() {
        page.answer = ""
        page.carding = !page.carding
    }

    function takeCard() {
        if (Light.takeCard(page.frame)) {
            page.carding = false
            page.tell("✓ " + Texts.t("ui.light.card_done"), false)
        }
    }

    // The card is written: with a greenscreen the wall is kept with it, which is worth keeping
    // without a picture too.
    function keep(file) {
        if (file === "") {
            page.tell("! " + Texts.t("ui.sucher.not_kept"), true)
        }
        const id = page.greenscreen ? Light.keep(file) : file !== "" ? Light.keepPicture(file) : ""
        if (id !== "" && file !== "") {
            page.tell("✓ " + Texts.t("ui.light.kept_now"), false)
        } else {
            frame.stay()
        }
        // The setup's checks, once, and not in the way of who is leaving: then at the next wall.
        if (page.greenscreen && id !== "" && !frame.leaving && (Data.parse(Light.homeView())?.asks ?? false)) {
            checks.open()
        }
        // Last: whoever waited to leave goes now.
        page.busy = false
    }

    // The chart's photo goes to the share sheet (no location in it), then the form opens in the
    // browser with the phone's model; the person attaches the photo there.
    function sendChart() {
        const picture = FixedCamera.takePicture()
        if (picture === "") {
            return
        }
        Platform.share(picture, "image/jpeg")
        const model = Platform.deviceModel()
        page.openLink(page.chartForm + "&title=" + encodeURIComponent("Farbtafel: " + model)
            + "&model=" + encodeURIComponent(model))
    }

    function restart() {
        page.tries = 0
        page.relock()
    }

    // Whether the camera can be measured with. Light or phone that moved meanwhile spoil the answer,
    // also to a curve: so it is asked again before the person is. Not in the dark: that stays.
    function check(full, half) {
        const note = Data.parse(Light.response(full, half))?.note ?? ""
        if (note === "") {
            page.tries = 0
        } else if (page.tries < page.triesMax && Data.parse(Light.measure(full)) !== null) {
            ++page.tries
            // Later: the camera is still telling.
            Qt.callLater(() => {
                if (page.holding) {
                    page.relock()
                }
            })
            return
        }
        page.cameraNote = note
    }

    function relock() {
        page.answer = ""
        page.cameraNote = ""
        page.view = null
        page.frame = ""
        FixedCamera.relock()
    }

    Timer {
        id: fade

        interval: page.keptMs
        onTriggered: page.answer = ""
    }
    Connections {
        target: FixedCamera
        enabled: page.opened

        function onResponse(full, half) {
            page.check(full, half)
        }
        function onFrame(json) {
            page.frame = json
            page.measure()
        }
    }
    Connections {
        target: Light
        enabled: page.opened

        // Told here, upright for the person; the window's bar would lie on its side.
        function onFailed(key) {
            page.tell("! " + Texts.t(key), true)
            Qt.callLater(() => page.Window.window.errorSeen = true)
        }
    }

    Item {
        implicitHeight: page.Window.height

        // The one live picture: every view shows it through its own ShaderEffectSource. Qt
        // Multimedia's VideoOutput hangs in the offscreen tests: no preview there.
        Loader {
            id: preview

            // As large as it gets on the screen: a pixel of the camera for each of the screen's.
            height: Math.min(page.Window.width, page.Window.height)
            width: height * Stops.RATIO
            active: FixedCamera.hasPreview

            sourceComponent: VideoOutput { fillMode: VideoOutput.Stretch }
        }
        // The card while it is made, under the frame's ground like the preview. The view as it was
        // at the shutter, with a greenscreen the wall whatever the view shows.
        Loader {
            active: page.busy

            sourceComponent: KeptView {
                foot: Data.parse(Light.foot()) ?? ({})
                viewId: page.greenscreen ? "false_color" : page.viewId
                look: page.look
                view: page.view
                video: preview.item
                turn: page.turn
                bands: page.greenscreen ? [] : page.bands
                chain: page.chain
                traces: FixedCamera.traceNumber
                side: preview.height
                // Not inside the signal: the loader must not drop the card that still speaks.
                onWritten: file => Qt.callLater(page.keep, file)
            }
        }
        // Over the preview, which only the view shows.
        CameraFrame {
            id: frame

            objectName: "cameraFrame"
            anchors.fill: parent
            names: page.exposing ? page.thirdsOffered.map(Exposure.text) : Views.ALL.map(v => Texts.t(v.short))
            spoken: page.exposing ? page.thirdsOffered.map(t => Data.fill(Texts.t("ui.camera.exposure_stops"), [Exposure.text(t)]))
                : Views.ALL.map(v => Texts.t(v.key))
            currentIndex: page.exposing ? page.thirdsOffered.indexOf(page.thirds) : Views.ALL.findIndex(v => v.id === page.viewId)
            filled: page.look.fill ?? false
            shutterText: page.carding ? Texts.t("ui.light.card_take") : Texts.t("ui.light.keep")
            busy: page.busy
            shutterEnabled: FixedCamera.locked && !page.busy && (page.carding ? page.frame !== "" : !page.greenscreen || page.view !== null)
            shutterTone: page.carding ? KanteStyle.accentColor : !page.greenscreen ? KanteStyle.stageTextColor : KanteStyle.readable(KanteStyle.positiveTextColor, KanteStyle.stageColor)
            onTurned: index => page.exposing ? page.expose("thirds", page.thirdsOffered[index]) : page.change("view", Views.ALL[index].id)
            onFillAsked: filled => page.change("fill", filled)
            onSettings: sheet.open()
            onLeaveAsked: page.close()
            onKeptAsked: page.swap("ListPage", {})
            onShot: page.carding ? page.takeCard() : page.busy = true

            tools: ViewTools {
                upright: frame.lying
                room: frame.toolsRoom
                // The view's own make room while the exposure is set.
                viewId: page.exposing ? "" : page.viewId
                look: page.look
                // The grey card is the greenscreen's, whatever the view; the exposure the monitor's.
                ahead: !page.greenscreen ? Exposure.switches({ thirds: page.thirds, exposing: page.exposing, held: null }, key => Texts.t(key)) : [{ name: "cardButton", key: "card", text: "ui.light.short.card",
                    spoken: page.carding ? "ui.cancel" : "ui.light.card", on: page.carding, next: !page.carding }]
                onSwitched: (key, value) => key === "card" ? page.card() : ["exposing", "thirds"].includes(key) ? page.expose(key, value) : page.change(key, value)
            }
            // The slot takes the line's room at rest, not its height: opened, it lies over the rest.
            status: Item {
                implicitHeight: line.implicitHeight

                WallLine {
                    id: line

                    width: parent.width
                    measuring: page.greenscreen && (page.carding || !Views.TRACES.includes(page.viewId))
                    view: page.carding ? null : page.view
                    answer: page.answer
                    hint: page.carding ? Texts.t("ui.light.card_hint") : ""
                    answerBad: page.answerBad
                    notes: !page.greenscreen ? [] : [page.cameraNote].concat(page.carding ? [] : (page.view?.notes ?? [])).filter(n => n !== "")
                }
            }
            after: KanteOverlayButton {
                objectName: "relockButton"
                minHeight: KanteStyle.unit(48)
                // Also after a failure: it opens a camera that was lost.
                enabled: FixedCamera.locked || FixedCamera.error !== ""
                text: Texts.t("ui.light.short.relock")
                Accessible.name: Texts.t("ui.light.relock")
                onClicked: page.restart()
            }

            mode: KanteOverlayButton {
                objectName: "greenButton"
                minHeight: KanteStyle.unit(48)
                checked: page.greenscreen
                text: Texts.t("ui.light.short.greenscreen")
                Accessible.name: Texts.t("ui.light.greenscreen")
                onClicked: page.turnGreen(!page.greenscreen)
            }

            AnalysisView {
                id: analysis

                objectName: "meterView"
                anchors.fill: parent
                viewId: page.viewId
                filled: frame.filled
                insetLeft: frame.insetLeft
                insetRight: frame.insetRight
                insetTop: frame.insetTop
                insetBottom: frame.insetBottom
                look: page.look
                view: page.view
                video: preview.item
                turn: page.turn
                carding: page.carding
                bands: page.bands
                chain: page.chain
                traces: FixedCamera.traceNumber
            }
        }
        Rectangle {
            visible: page.note !== ""
            anchors.centerIn: parent
            width: noteText.width + 2 * KanteStyle.unit(16)
            height: noteText.height + 2 * KanteStyle.unit(12)
            color: KanteStyle.stageColor

            Text {
                id: noteText

                objectName: "meterNote"
                anchors.centerIn: parent
                width: Math.min(implicitWidth, page.width - 4 * KanteStyle.unit(16))
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: page.note
                color: KanteStyle.stageTextColor
                font: KanteStyle.defaultFont
            }
        }
    }

    CheckSheet { id: checks }
    ViewSheet {
        id: sheet

        look: page.look
        viewId: page.viewId
        onChanged: (key, value) => page.change(key, value)
        onChart: page.sendChart()
        onLutChanged: page.readLook()
        onModeAsked: green => page.turnGreen(green)
        // In place of the camera, which stops meanwhile; back opens it again.
        onAllAsked: frame.whenWritten(() => page.swap("shell/SettingsPage", { section: "light", returnTo: { name: "licht/MeasurePage", props: {} } }))
    }
}
