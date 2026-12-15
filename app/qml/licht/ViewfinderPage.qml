import QtQuick
import QtMultimedia
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data

// The viewfinder (owner, 14.12.2026): the back camera's picture over the whole screen, with the
// frame lines and the look LUT of the meter (`Light.look`, `Light.chain`) and nothing else. The
// zoom crops the main lens (`Capture.zoom`).
//
//   ┌─────────────────────────────────┐
//   │ ‹                   [Rahmen][LUT][⋯]
//   │ ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░ │
//   │            picture        [0,5×]│
//   │              +            [ 1× ]│
//   │ ░░░░░░░░░░░░░░░░░░░░░░░░░ [ 2× ]│
//   └─────────────────────────────────┘
//
// Kept by PageCache for the whole run, like the photo's page (`vfx/CameraPage`): Qt holds a bare
// pointer to the preview it was given, so a preview is never destroyed; each page hands its own to
// `Capture` as it is opened.
ShellPage {
    id: page

    objectName: "viewfinderPage"

    // The whole window, also where pages stand side by side (`Main.qml`).
    readonly property bool alone: true
    // The zoom steps offered, where the camera reaches them.
    readonly property var steps: [0.5, 1, 2, 3, 5]
    // A step the camera reaches within this, and the step shown as chosen within that.
    readonly property real reach: 0.01
    readonly property real near: 0.05
    property var look: ({})
    // The colour chain (`Light.chain`), null while no LUT is shown.
    property var chain: null
    readonly property real frameRatio: (look.frame_on ?? true) ? (look.frame_ratio ?? 0) : 0
    readonly property string note: Capture.error !== "" ? Texts.t(Capture.error) : ""

    folder: "licht/"
    title: Texts.t("ui.light.finder")
    header: null
    padding: 0

    function read() {
        page.look = Data.parse(Light.look()) ?? ({})
        page.chain = Data.parse(Light.chain()) ?? null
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
            Capture.videoSink = preview.item.videoSink
        }
    }
    Component.onDestruction: Capture.closeCamera()

    // Stopping the camera holds the app for a moment: once the page is out of sight (as
    // `vfx/CameraPage`).
    Timer {
        id: closing

        interval: 600
        onTriggered: {
            Capture.closeCamera()
            preview.item?.clearOutput()
        }
    }

    // A switch or the frame menu changed the look: saved at once, shown if the session took it.
    function change(key, value) {
        const next = Object.assign({}, page.look)
        next[key] = value
        if (Light.setLook(JSON.stringify(next))) {
            page.read()
        }
    }

    Rectangle {
        implicitHeight: page.Window.height
        color: KanteStyle.stageColor

        // Qt Multimedia's VideoOutput hangs in the offscreen tests: the test double has no preview.
        Loader {
            id: preview

            objectName: "finderPreview"
            anchors.fill: parent
            visible: Capture.cameraReady
            active: Capture.hasPreview

            sourceComponent: VideoOutput {
                fillMode: VideoOutput.PreserveAspectFit
            }
        }
        // Where the picture is: the frame lines and the LUT lie on it only.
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
            KanteFrameGuide {
                objectName: "finderFrame"
                anchors.fill: parent
                ratio: page.frameRatio
                sourceRatio: picture.height > 0 ? picture.width / picture.height : 1
                label: Texts.number(Math.round(page.frameRatio * 100) / 100) + " : 1"
            }
        }
        PinchHandler {
            id: pinch

            property real from: 1

            target: null
            onActiveChanged: pinch.from = Capture.zoom
            onActiveScaleChanged: Capture.setZoom(pinch.from * pinch.activeScale)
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
        KanteOverlayButton {
            objectName: "finderBack"
            anchors.left: parent.left
            anchors.top: parent.top
            anchors.margins: KanteStyle.unit(8)
            implicitHeight: KanteStyle.unit(48)
            text: "‹"
            Accessible.name: Texts.t("ui.back")
            onClicked: page.leave()
        }
        ViewTools {
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: KanteStyle.unit(8)
            columns: 3
            viewId: "picture"
            look: page.look
            onSwitched: (key, value) => page.change(key, value)
            onMenu: (viewId, at) => frameMenu.show(at)
        }
        Column {
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            anchors.margins: KanteStyle.unit(8)
            spacing: KanteStyle.unit(6)

            Repeater {
                model: page.steps.filter(s => s >= Capture.zoomMin - page.reach && s <= Capture.zoomMax + page.reach)

                KanteOverlayButton {
                    required property real modelData

                    objectName: "zoom_" + modelData
                    implicitHeight: KanteStyle.unit(48)
                    checked: Math.abs(Capture.zoom - modelData) < page.near
                    text: Texts.number(modelData) + "×"
                    onClicked: Capture.setZoom(modelData)
                }
            }
        }
        Text {
            objectName: "finderZoom"
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.margins: KanteStyle.unit(12)
            text: Texts.number(Math.round(Capture.zoom * 10) / 10) + "×"
            color: KanteStyle.stageTextColor
            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
        }
    }

    // Made at the first "⋯".
    Loader {
        id: frameMenu

        function show(at) {
            frameMenu.active = true
            frameMenu.item.ratio = page.look.frame_ratio ?? 0
            frameMenu.item.openAt(at)
        }

        active: false

        sourceComponent: FrameMenu {
            canChart: false
            onChosen: r => {
                page.change("frame_ratio", r)
                page.change("frame_on", true)
                close()
            }
        }
    }
}
