import QtQuick
import QtMultimedia
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../licht"
import "../shell/data.js" as Data
import "../shell/exposure.js" as Exposure
import "lenses.js" as Lenses

// The Sucher (E-30), the module's first page: the back camera's picture as a lens of a focal length
// shows it on the project's camera format, with its own frame lines and look LUT (`Sucher.look`;
// the LUTs loaded are one list with Licht's, `Light.luts`), and the shutter that keeps the frame's inside as seen with
// a line under it (`StillCard`, `Sucher.keep`). Whichever lens of the phone comes nearest is used.
// The focal length is set on the wheel of `CameraFrame`, as Licht's views are, or with two fingers:
// one of the project's primes, or anything its zoom lens reaches (`Sucher.lenses`). What can be set
// is behind the gear, what was kept behind "BILDER".
//
// The match (`tuning`): the film camera's focal length stands on the wheel, and two fingers or the
// steps size the phone's picture until both show the same; it holds for the phone (`Sucher.scale`).
//
// Kept by PageCache for the whole run, like the photo's page: the preview is handed to `Finder`
// as the page opens.
ShellPage {
    id: page

    objectName: "finderPage"

    // The whole window, also where pages stand side by side (`Main.qml`).
    readonly property bool alone: true
    // The location the stills are kept at, "" for none (`Sucher.places`).
    property string place: ""
    property string placeName: ""
    // The focal lengths offered, in mm on the project's format.
    property var lenses: ({ kind: "set", set: [35], zoom_min: 18, zoom_max: 135 })
    readonly property bool zooms: page.lenses.kind === "zoom"
    // The step the wheel stands at: the nearest to the focal length asked for.
    readonly property int step: Finder.wanted > 0 ? Lenses.nearest(page.lenses.set, Finder.wanted) : 0
    // The phone's lens is being matched with a film camera's.
    property bool tuning: false
    // The match as last read: `scale` is the one being made while `tuning`.
    property real keptScale: 1
    property real scale: 1
    // The exposure by hand: thirds of a stop from the camera's own choice, whether that stands
    // still, and whether the wheel sets it now. They hold until the app is closed; a camera opened
    // anew (another lens, back from the pictures) finds the exposure it holds again.
    property int thirds: 0
    property bool held: false
    property bool exposing: false
    readonly property var thirdsOffered: Exposure.thirds(Finder.exposureReach)
    readonly property real tuneStep: 0.005
    readonly property int keptMs: 2000
    property bool hasProject: false
    property var format: ({ name: "", width_mm: 0, height_mm: 0 })
    property var look: ({})
    // The colour chain (`Light.chainOf`), null while no LUT is shown.
    property var chain: null
    property string lutName: ""
    readonly property real frameRatio: (look.frame_on ?? true) ? (look.frame_ratio ?? 0) : 0
    readonly property string note: !page.hasProject ? Texts.t("ui.sucher.no_project")
        : !Finder.available ? Texts.t("ui.sucher.no_camera") : Finder.error !== "" ? Texts.t(Finder.error) : ""
    // Where the preview shows the picture whole; all of the stage without a preview (a test sets its own).
    property rect contentRect: preview.item?.contentRect ?? Qt.rect(0, 0, view.width, view.height)
    // How much it grows to fill the stage, about the middle.
    readonly property real grow: !frame.filled || contentRect.width <= 0 || contentRect.height <= 0 ? 1
        : Math.max(view.width / contentRect.width, view.height / contentRect.height)
    // Where the view asked for lies in the stage; filled, beyond its edges.
    readonly property rect wholeRect: page.about(page.contentRect, page.grow)
    // Where the picture lies: all of it, or smaller where the phone's lens is not wide enough.
    readonly property rect pictureRect: page.about(page.contentRect, page.grow * Finder.share)
    // What became of a still, for a moment.
    property string answer: ""
    property bool answerBad: false
    // The shutter was pressed and the still is being made; no second one meanwhile.
    property bool busy: false

    folder: "sucher/"
    title: Texts.t("ui.sucher.title")
    header: null
    padding: 0

    // `rect` made larger about the stage's middle.
    function about(rect, times) {
        return Qt.rect(view.width / 2 + (rect.x - view.width / 2) * times, view.height / 2 + (rect.y - view.height / 2) * times,
                       rect.width * times, rect.height * times)
    }

    // Turned, by wheel or fingers: as the project's lens can stand.
    function turn(mm) {
        page.begun = true
        Finder.setFocal(Lenses.held(page.lenses, mm))
    }
    // False until the first picture, which tells what the phone reaches, or a choice by hand.
    property bool begun: false

    // The camera began at its own focal length: one near it that the phone can show whole. Later
    // only where the project has other lenses now.
    function holdLens() {
        if (Finder.wanted <= 0 || !page.begun && !Finder.ready) {
            return
        }
        const mm = page.begun ? Lenses.held(page.lenses, Finder.wanted) : Lenses.first(page.lenses, Finder.wanted, Finder.widest)
        page.begun = true
        if (mm !== Finder.wanted) {
            Finder.setFocal(mm)
        }
    }
    function expose(key, value) {
        page[key] = value
        Finder.setExposure(page.thirds / 3, page.held ? Finder.Held : Finder.Automatic)
    }
    function tune(scale) {
        page.scale = Math.max(Lenses.SCALE_MIN, Math.min(Lenses.SCALE_MAX, scale))
        Finder.setScale(page.scale)
    }
    // Kept for this phone, or back to what was.
    function endTuning(keep) {
        page.tuning = false
        if (keep && Sucher.setScale(page.scale)) {
            page.tell("✓ " + Texts.t("ui.sucher.match.kept"), false)
        }
        page.read()
    }

    function read() {
        page.hasProject = Sucher.hasProject()
        page.format = Data.parse(Sucher.format()) ?? page.format
        const look = Data.parse(Sucher.look()) ?? ({})
        // Removed since, in Licht's settings: none is chosen.
        const lut = (Data.parse(Light.luts()) ?? []).find(l => l.id === look.lut) ?? null
        look.lut = lut?.id ?? null
        page.look = look
        page.chain = lut && look.lut_on ? Data.parse(Light.chainOf(lut.id)) : null
        page.lutName = page.chain ? lut.name : ""
        page.showsPosition = (Data.parse(Sucher.footFields()) ?? []).some(f => f.key === "position" && f.shown)
        page.lenses = Data.parse(Sucher.lenses()) ?? page.lenses
        // A match that is running goes on, unless the one kept was put back meanwhile.
        const kept = Sucher.scale()
        if (!page.tuning || kept !== page.keptScale) {
            page.scale = kept
        }
        page.keptScale = kept
        Finder.setFormat(page.format.width_mm, page.format.height_mm)
        Finder.setFrame(page.frameRatio)
        Finder.setScale(page.scale)
        page.holdLens()
    }
    Connections {
        target: Finder
        enabled: page.opened

        function onReadyChanged() {
            page.holdLens()
            page.askPosition()
        }
    }
    Connections {
        target: Position
        enabled: page.opened && page.asked

        function onAnswered(granted) {
            if (!granted && page.showsPosition) {
                page.tell("! " + Texts.t("ui.sucher.position_off"), true)
            }
        }
    }

    // The camera starts with the tap that opens the page; its permission is asked then.
    onOpenedChanged: {
        if (!page.opened) {
            closing.start()
            page.tuning = false
            page.exposing = false
            page.place = ""
            page.placeName = ""
            Platform.setTurning(Platform.Turning.Upright)
            return
        }
        closing.stop()
        page.read()
        Platform.setTurning(Platform.Turning.Free)
        if (preview.item) {
            Finder.videoSink = preview.item.videoSink
        }
        page.answer = ""
        page.asked = false
        if (page.hasProject) {
            Finder.open()
            page.askPosition()
        }
    }
    Component.onDestruction: Finder.close()

    // The system's back waits for a picture being made, as the button does.
    onBackRequested: event => {
        if (page.busy) {
            event.accepted = true
            frame.whenWritten(page.close)
        }
    }

    // Stopping the camera holds the app for a moment: once the page is out of sight.
    Timer {
        id: closing

        interval: 600
        onTriggered: Finder.close()
    }

    // A switch or the sheet behind the gear changed the look: saved at once, shown if it was taken.
    function change(key, value) {
        const next = Object.assign({}, page.look)
        next[key] = value
        if (Sucher.setLook(JSON.stringify(next))) {
            page.read()
        }
    }

    function tell(text, bad) {
        page.answer = text
        page.answerBad = bad
        fade.restart()
    }

    Timer {
        id: fade

        interval: page.keptMs * (page.answerBad ? 3 : 1)
        onTriggered: page.answer = ""
    }

    // Opened from a location's page ("Ohne Drehort" too), its stills are the page below; at a
    // location, but opened from the thumb bar, they are not.
    function showKept() {
        const win = page.Window.window
        const stack = win.pageStack
        if (page.placeName !== "" && stack.get(stack.currentIndex - 1) === win.pages.items["sucher/PlacePage"]) {
            page.close()
            return
        }
        if (page.placeName !== "") {
            page.swap("PlacePage", { place: page.place, placeName: page.placeName })
            return
        }
        page.swap("ListPage", {})
    }

    // What the still keeps of `view`: the frame's inside, or the whole picture.
    function crop() {
        const f = page.frameRatio > 0 ? guide.frame : Qt.rect(0, 0, guide.width, guide.height)
        return Qt.rect(guide.x + f.x, guide.y + f.y, f.width, f.height)
    }

    // What the bridge is told of the still: its focal length as the shutter is pressed.
    property real shotFocal: 0
    // And where the phone was, `{lat, lon}` or empty: only where the line shows it is it looked for.
    property bool showsPosition: false
    // Asked since the page opened: the permission may be gone (given once only, a new phone).
    property bool asked: false
    property var shotAt: ({})

    Binding {
        target: Position
        property: "following"
        value: page.visible && page.showsPosition && Qt.application.state === Qt.ApplicationActive
    }

    // Only with the camera running: two questions at once and the system drops one.
    function askPosition() {
        if (Finder.ready && page.showsPosition && !page.asked) {
            page.asked = true
            Position.ask()
        }
    }

    function shoot() {
        page.shotFocal = Finder.focal
        page.shotAt = page.showsPosition ? Position.last() : ({})
        page.busy = true
    }

    function keep(file) {
        const id = file !== "" ? Sucher.keep(file, page.shotFocal, page.frameRatio, page.frameRatio > 0 ? 1 : 0,
                                             page.lutName, page.place, page.shotAt.lat ?? NaN, page.shotAt.lon ?? NaN) : ""
        page.tell(id !== "" ? "✓ " + Texts.t("ui.sucher.kept") : "! " + Texts.t("ui.sucher.not_kept"), id === "")
        if (id === "") {
            frame.stay()
        }
        // Last: whoever waited to leave goes now.
        page.busy = false
    }

    Rectangle {
        implicitHeight: page.Window.height
        color: KanteStyle.stageColor

        // The picture as seen (LUT included, frame lines not), cut to the frame, with its line:
        // under the page's ground while it is made.
        Loader {
            z: -1
            active: page.busy

            sourceComponent: StillCard {
                columns: 1
                foot: Data.parse(Sucher.foot(page.shotFocal, page.frameRatio, page.frameRatio > 0 ? 1 : 0,
                                             page.lutName, page.place, page.shotAt.lat ?? NaN, page.shotAt.lon ?? NaN)) ?? ({})
                // Not inside the signal: the loader must not drop the card that still speaks.
                onWritten: file => Qt.callLater(page.keep, file)

                ShaderEffectSource {
                    readonly property rect cut: page.crop()

                    objectName: "stillCut"
                    width: cut.width
                    height: cut.height
                    sourceItem: view
                    sourceRect: cut
                }
            }
        }
        CameraFrame {
            id: frame

            objectName: "cameraFrame"
            anchors.fill: parent
            names: page.exposing ? page.thirdsOffered.map(Exposure.text) : page.lenses.set.map(mm => Texts.number(mm))
            spoken: page.exposing ? page.thirdsOffered.map(t => Data.fill(Texts.t("ui.camera.exposure_stops"), [Exposure.text(t)]))
                : page.lenses.set.map(mm => Texts.number(mm) + " mm")
            currentIndex: page.exposing ? Math.max(0, page.thirdsOffered.indexOf(page.thirds)) : page.step
            zoom: page.zooms && !page.exposing ? { from: page.lenses.zoom_min, to: page.lenses.zoom_max, marks: Lenses.marks(page.lenses.zoom_min, page.lenses.zoom_max) } : null
            zoomValue: Finder.wanted
            filled: page.look.fill ?? false
            shutterText: Texts.t("ui.sucher.keep")
            busy: page.busy
            shutterEnabled: Finder.ready && !page.busy && !page.tuning && page.hasProject
            onTurned: index => page.exposing ? page.expose("thirds", page.thirdsOffered[index]) : page.turn(page.lenses.set[index])
            onZoomed: mm => page.turn(mm)
            onFillAsked: filled => page.change("fill", filled)
            onSettings: sheet.open()
            onKeptAsked: page.showKept()
            onLeaveAsked: page.close()
            onShot: page.shoot()

            tools: page.tuning ? matchTools : viewTools
            // On its side in the room beside the picture, which they must not cover; filled, as
            // narrow. Upright always two lines, so the picture stays still.
            status: Column {
                id: words

                readonly property real beside: picture.x - 2 * frame.gap
                readonly property real room: !frame.lying ? width : beside > KanteStyle.unit(64) ? beside : KanteStyle.unit(160)

                spacing: KanteStyle.unit(2)

                Text {
                    objectName: "finderFocal"
                    width: words.room
                    wrapMode: frame.lying ? Text.Wrap : Text.NoWrap
                    elide: frame.lying ? Text.ElideNone : Text.ElideRight
                    // In tenths, as the still's line says it: "35,4 mm · Super 35".
                    text: Texts.t("ui.sucher.focal").replace("%1", Texts.number(Math.round(Finder.focal * 10) / 10))
                                                    .replace("%2", page.format.name)
                    color: KanteStyle.stageTextColor
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
                }
                // What became of the still, else what the phone cannot reach, else where it is kept.
                Text {
                    readonly property bool out: Finder.reach !== Finder.Within
                    readonly property string reach: Texts.t(Finder.reach === Finder.TooWide ? "ui.sucher.too_wide" : "ui.sucher.too_long")

                    objectName: "finderSaid"
                    width: words.room
                    wrapMode: frame.lying ? Text.Wrap : Text.NoWrap
                    elide: frame.lying ? Text.ElideNone : Text.ElideRight
                    text: page.tuning ? Data.fill(Texts.t("ui.sucher.match.now"), [(page.scale < 1 ? "+" : "") + Texts.number(Lenses.matched(page.scale))])
                        : page.answer !== "" ? page.answer : out ? "! " + reach : page.place !== "" ? page.placeName : Texts.t("ui.sucher.no_place")
                    color: page.tuning ? KanteStyle.stageTextColor : page.answer !== "" ? KanteStyle.readable(page.answerBad ? KanteStyle.warningColor : KanteStyle.positiveTextColor, KanteStyle.stageColor)
                        : out ? KanteStyle.readable(KanteStyle.warningColor, KanteStyle.stageColor) : KanteStyle.stageTextColor
                    font: KanteStyle.defaultFont
                }
            }

            // The preview and the LUT on it, nothing over them: what the shutter grabs.
            Item {
                id: view

                anchors.fill: parent

                MissingView {
                    objectName: "missingView"
                    visible: Finder.share < 1 && Finder.ready
                    x: page.wholeRect.x
                    y: page.wholeRect.y
                    width: page.wholeRect.width
                    height: page.wholeRect.height
                    seen: Qt.rect(page.pictureRect.x - x, page.pictureRect.y - y, page.pictureRect.width, page.pictureRect.height)
                }

                // Filled, it grows beyond the stage as a whole: cropped by VideoOutput itself, the
                // still would have nothing beyond the stage's edge.
                Item {
                    id: film

                    anchors.fill: parent

                    // Qt Multimedia's VideoOutput hangs in the offscreen tests: the test double has no preview.
                    Loader {
                        id: preview

                        objectName: "finderPreview"
                        anchors.fill: parent
                        scale: page.grow * Finder.share
                        visible: Finder.ready
                        active: Finder.hasPreview

                        sourceComponent: VideoOutput { fillMode: VideoOutput.PreserveAspectFit }
                    }
                }
                // Where the picture is, as seen: the LUT lies on it. What the shutter keeps.
                Item {
                    id: picture

                    x: page.pictureRect.x
                    y: page.pictureRect.y
                    width: page.pictureRect.width
                    height: page.pictureRect.height

                    // With a LUT the picture is drawn through it: the preview hides, its copy goes in.
                    ShaderEffectSource {
                        id: live

                        anchors.fill: parent
                        visible: lut.active
                        sourceItem: lut.active ? film : null
                        sourceRect: page.pictureRect
                        live: true
                        hideSource: true
                    }
                    Loader {
                        id: lut

                        anchors.fill: parent
                        active: page.chain !== null && preview.item !== null

                        sourceComponent: KanteLutLayer {
                            objectName: "finderLut"
                            source: live
                            decode: "srgb"
                            matrix: page.chain.matrix
                            encode: page.chain.encode
                            lutSource: "file://" + page.chain.strip
                            lutSize: page.chain.size
                        }
                    }
                }
            }
            // Over the picture, not in it: the still keeps the frame's inside without its lines.
            KanteFrameGuide {
                id: guide

                objectName: "finderFrame"
                x: page.wholeRect.x
                y: page.wholeRect.y
                width: page.wholeRect.width
                height: page.wholeRect.height
                ratio: page.frameRatio
                sourceRatio: height > 0 ? width / height : 1
                label: Texts.number(Math.round(page.frameRatio * 100) / 100) + " : 1"
            }
            PinchHandler {
                id: pinch

                property real from: 0

                target: null
                onActiveChanged: pinch.from = page.tuning ? page.scale : Finder.wanted
                onActiveScaleChanged: {
                    if (page.tuning) {
                        page.tune(pinch.from / pinch.activeScale)
                        return
                    }
                    page.turn(pinch.from * pinch.activeScale)
                }
            }
        }
        Text {
            objectName: "finderNote"
            visible: page.note !== ""
            anchors.centerIn: parent
            width: parent.width * 0.7
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            text: page.note
            color: KanteStyle.stageTextColor
            font: KanteStyle.defaultFont
        }
    }

    ViewSheet {
        id: sheet

        look: page.look
        viewId: "lens"
        keeper: Sucher
        sections: ["lens", "picture", "lut", "format", "foot"]
        more: ({ lens: { name: "ui.sucher.lens", body: lensChoice }, format: { name: "ui.sucher.format", body: formatChoice }, foot: { name: "ui.sucher.foot", body: fieldChoice } })
        onLutChanged: page.read()
        canChart: false
        // In place of the camera, which stops meanwhile; back opens it again.
        onAllAsked: frame.whenWritten(() => page.swap("shell/SettingsPage", { section: "sucher", returnTo: { name: "sucher/FinderPage", props: { place: page.place, placeName: page.placeName } } }))
        onChanged: (key, value) => page.change(key, value)
    }
    Component {
        id: viewTools

        ViewTools {
            upright: frame.lying
            room: frame.toolsRoom
            // The frame and the LUT make room while the exposure is set.
            viewId: page.exposing ? "" : "picture"
            look: page.look
            ahead: Finder.exposureReach > 0 ? Exposure.switches(page, key => Texts.t(key)) : []
            onSwitched: (key, value) => ["exposing", "thirds", "held"].includes(key) ? page.expose(key, value) : page.change(key, value)
        }
    }
    Component {
        id: matchTools

        MatchTools {
            upright: frame.lying
            // A step sizes the picture, not the focal length: larger is a shorter one.
            onStepped: way => page.tune(1 / (1 / page.scale + way * page.tuneStep))
            onDone: page.endTuning(true)
            onCancelled: page.endTuning(false)
        }
    }
    Component {
        id: lensChoice

        LensChoice {
            canTune: true
            onChanged: page.read()
            onTuneAsked: {
                sheet.close()
                page.exposing = false      // the wheel sets the film camera's focal length
                page.tuning = true
            }
        }
    }
    Component {
        id: formatChoice

        FormatChoice { onChanged: page.read() }
    }
    Component {
        id: fieldChoice

        FootChoice { onChanged: page.read() }
    }
}
