import QtQuick
import QtMultimedia
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../licht"
import "../shell/data.js" as Data

// The Sucher (E-30): the back camera's picture over the whole screen as a lens of a focal length
// shows it on the project's camera format, with the frame lines and the look LUT of Licht
// (`Light.look`, `Light.chain`, E-29), and the shutter that keeps the frame's inside as seen with
// a line under it (`StillCard`, `Sucher.keep`). Whichever lens of the phone comes nearest is used.
//
//   ┌─────────────────────────────────┐
//   │ ‹  Rittersaal        [Rahmen][LUT][⚙]
//   │ ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░ │
//   │            picture         [ 18]│
//   │                            [ 35]│
//   │ ░░░░░░░░░░░░░░░░░░░░░░░░░  [ 85]│
//   │   50 mm · Super 35     ( ◉ )    │
//   └─────────────────────────────────┘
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
    readonly property var steps: [18, 25, 35, 50, 85, 135]
    // A step counts as chosen within this, in mm.
    readonly property real near: 0.5
    property var format: ({ name: "", width_mm: 0, height_mm: 0 })
    property var look: ({})
    // The colour chain (`Light.chain`), null while no LUT is shown.
    property var chain: null
    property string lutName: ""
    readonly property real frameRatio: (look.frame_on ?? true) ? (look.frame_ratio ?? 0) : 0
    readonly property string note: Finder.error !== "" ? Texts.t(Finder.error) : ""
    // The shutter was pressed and the still is being made; no second one meanwhile.
    property bool busy: false

    folder: "sucher/"
    title: Texts.t("ui.sucher.title")
    header: null
    padding: 0

    function read() {
        page.format = Data.parse(Sucher.format()) ?? page.format
        page.look = Data.parse(Light.look()) ?? ({})
        page.chain = (page.look.lut_on ?? false) ? (Data.parse(Light.chain()) ?? null) : null
        const luts = Data.parse(Light.luts()) ?? []
        page.lutName = page.chain ? (luts.find(l => l.id === page.look.lut)?.name ?? "") : ""
        Finder.setFormat(page.format.width_mm, page.format.height_mm)
    }

    // The tap that opened the page opened the camera; the preview is this page's from now.
    onOpenedChanged: {
        if (!page.opened) {
            closing.start()
            Platform.setTurning(Platform.Turning.Upright)
            return
        }
        closing.stop()
        page.read()
        Platform.setTurning(Platform.Turning.Free)
        if (preview.item) {
            Finder.videoSink = preview.item.videoSink
        }
    }
    Component.onDestruction: Finder.close()

    // Stopping the camera holds the app for a moment: once the page is out of sight.
    Timer {
        id: closing

        interval: 600
        onTriggered: Finder.close()
    }

    // A switch or the sheet behind the gear changed the look: saved at once, shown if Licht took it.
    function change(key, value) {
        const next = Object.assign({}, page.look)
        next[key] = value
        if (Light.setLook(JSON.stringify(next))) {
            page.read()
        }
    }

    // What the still keeps of `view`: the frame's inside, or the whole picture.
    function crop() {
        const f = page.frameRatio > 0 ? guide.frame : Qt.rect(0, 0, picture.width, picture.height)
        return Qt.rect(picture.x + f.x, picture.y + f.y, f.width, f.height)
    }

    // What the bridge is told of the still: its focal length as the shutter is pressed.
    property real shotFocal: 0

    function shoot() {
        page.shotFocal = Finder.focal
        page.busy = true
    }

    function keep(file) {
        const id = file !== "" ? Sucher.keep(file, page.shotFocal, page.frameRatio, page.frameRatio > 0 ? 1 : 0,
                                             page.lutName, page.place, NaN, NaN) : ""
        page.busy = false
        if (id !== "") {
            page.kept.tell()
            return
        }
        page.lost.tell()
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
                                             page.lutName, page.place, NaN, NaN)) ?? ({})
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
        // The preview and the LUT on it, nothing over them: what the shutter grabs.
        Item {
            id: view

            anchors.fill: parent

            // Qt Multimedia's VideoOutput hangs in the offscreen tests: the test double has no preview.
            Loader {
                id: preview

                objectName: "finderPreview"
                anchors.fill: parent
                visible: Finder.ready
                active: Finder.hasPreview

                sourceComponent: VideoOutput {
                    fillMode: VideoOutput.PreserveAspectFit
                }
            }
            // Where the picture is, as seen: the LUT lies on it. What the shutter keeps.
            Item {
                id: picture

                readonly property rect at: preview.item?.contentRect ?? Qt.rect(0, 0, parent.width, parent.height)

                x: at.x
                y: at.y
                width: at.width
                height: at.height

                // With a LUT the picture is drawn through it: the preview hides, its copy goes in.
                ShaderEffectSource {
                    id: live

                    anchors.fill: parent
                    visible: lut.active
                    sourceItem: lut.active ? preview.item : null
                    sourceRect: picture.at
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
            x: picture.x
            y: picture.y
            width: picture.width
            height: picture.height
            ratio: page.frameRatio
            sourceRatio: picture.height > 0 ? picture.width / picture.height : 1
            label: Texts.number(Math.round(page.frameRatio * 100) / 100) + " : 1"
        }
        PinchHandler {
            id: pinch

            property real from: 0

            target: null
            onActiveChanged: pinch.from = Finder.focal
            onActiveScaleChanged: Finder.setFocal(pinch.from * pinch.activeScale)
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
        Row {
            anchors.left: parent.left
            anchors.top: parent.top
            anchors.margins: KanteStyle.unit(8)
            spacing: KanteStyle.unit(8)

            KanteOverlayButton {
                objectName: "finderBack"
                implicitHeight: KanteStyle.unit(48)
                text: "‹"
                Accessible.name: Texts.t("ui.back")
                onClicked: page.leave()
            }
            Text {
                objectName: "finderPlace"
                anchors.verticalCenter: parent.verticalCenter
                text: page.place !== "" ? page.placeName : Texts.t("ui.sucher.no_place")
                color: KanteStyle.stageTextColor
                font: KanteStyle.labelFont()
            }
        }
        Row {
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: KanteStyle.unit(8)
            spacing: KanteStyle.unit(6)

            ViewTools {
                viewId: "picture"
                look: page.look
                onSwitched: (key, value) => page.change(key, value)
            }
            KanteOverlayButton {
                objectName: "gearButton"
                minHeight: KanteStyle.unit(48)
                text: Texts.t("ui.camera.settings")
                sign: KanteGear {}
                onClicked: sheet.open()
            }
        }
        Column {
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            anchors.margins: KanteStyle.unit(8)
            spacing: KanteStyle.unit(6)

            Repeater {
                model: page.steps

                KanteOverlayButton {
                    required property real modelData

                    objectName: "focal_" + modelData
                    implicitHeight: KanteStyle.unit(48)
                    checked: Math.abs(Finder.focal - modelData) < page.near
                    text: Texts.number(modelData)
                    onClicked: Finder.setFocal(modelData)
                }
            }
        }
        Column {
            anchors.left: parent.left
            anchors.bottom: parent.bottom
            anchors.margins: KanteStyle.unit(12)
            spacing: KanteStyle.unit(2)

            Text {
                objectName: "finderFocal"
                // In tenths, as the still's band says it: "35,4 mm · Super 35".
                text: Texts.t("ui.sucher.focal").replace("%1", Texts.number(Math.round(Finder.focal * 10) / 10))
                                                .replace("%2", page.format.name)
                color: KanteStyle.stageTextColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
            }
            Text {
                objectName: "finderReach"
                visible: Finder.reach !== Finder.Within
                text: Texts.t(Finder.reach === Finder.TooWide ? "ui.sucher.too_wide" : "ui.sucher.too_long")
                color: KanteStyle.warningColor
                font: KanteStyle.labelFont()
            }
        }
        KanteOverlayButton {
            id: shutter

            objectName: "finderShutter"
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: KanteStyle.unit(16)
            implicitHeight: KanteStyle.unit(64)
            enabled: Finder.ready && !page.busy
            text: Texts.t("ui.sucher.keep")
            onClicked: page.shoot()
        }
    }

    // Nothing to tap: it goes sooner.
    readonly property PageToast kept: PageToast {
        owner: page
        above: shutter
        life: 4000
        kind: KanteToast.Kind.Ok
        text: Texts.t("ui.sucher.kept")
    }
    // The picture could not be written or kept (a full phone): said, not lost silently.
    readonly property PageToast lost: PageToast {
        owner: page
        above: shutter
        life: 6000
        kind: KanteToast.Kind.Warn
        text: Texts.t("ui.sucher.not_kept")
    }

    ViewSheet {
        id: sheet

        look: page.look
        viewId: "picture"
        sections: ["picture"]
        canChart: false
        onChanged: (key, value) => page.change(key, value)
    }
}
