import QtQuick
import Kante
import Companion.Bridge
import "stops.js" as Stops

// One analysis view of the meter: the picture with its frame lines, the wall in false colour, or
// the waveform over the picture. How it looks (frame, legend, opacity) is the person's choice, kept
// on the phone (`Light.look`).
//
//   ┌──────────────────────────┐   The sensor's picture lies as the sensor does; turned as a whole
//   │ name     ┌──────────┐    │   with what lies on it (the false colour's grid, the card), so the
//   │          │ picture  │ ▒  │   person sees it upright. Frame lines and legend are put on after
//   │          └──────────┘ ▒  │   the turn: they belong to the person's view, not the sensor's.
//   └──────────────────────────┘
Rectangle {
    id: one

    required property string viewId
    property var look: ({})
    // The last measurement (`Light.measure`), null for none.
    property var view: null
    // The live picture, one for all views; null without a preview (the tests).
    property Item video: null
    // How far the sensor's picture is turned for the person: 0, 90, 180 or 270.
    property int turn: 0
    property bool carding: false
    // The view's name in a corner, for the grid.
    property bool named: false
    property string name: ""
    // Room on the left for switches that float there.
    property real inset: 0

    readonly property bool turned: turn % 180 !== 0
    // The picture as the person sees it: 4:3 on its side, 3:4 upright.
    readonly property real pictureRatio: turned ? 1 / Stops.RATIO : Stops.RATIO
    readonly property bool measured: !carding && view !== null
    readonly property real frameRatio: (look.frame_on ?? true) ? (look.frame_ratio ?? 0) : 0

    color: KanteStyle.stageColor
    clip: true

    Item {
        id: place

        anchors.centerIn: parent
        anchors.horizontalCenterOffset: one.inset / 2
        width: Math.min(parent.width - one.inset, parent.height * one.pictureRatio)
        height: width / one.pictureRatio

        Item {
            anchors.centerIn: parent
            width: one.turned ? parent.height : parent.width
            height: one.turned ? parent.width : parent.height
            rotation: one.turn

            // Behind the waveform only when it is seen through.
            ShaderEffectSource {
                objectName: "livePicture"
                anchors.fill: parent
                visible: one.video !== null && (one.viewId !== "wave" || (one.look.wave_opacity ?? 1) < 1)
                sourceItem: one.video
                live: true
            }
            // Each view makes only what it shows.
            Loader {
                anchors.fill: parent
                active: one.viewId === "false_color"

                sourceComponent: WallColor {
                    objectName: "wallColor"
                    visible: one.measured
                    values: one.view?.stops ?? []
                    columns: one.view?.columns ?? Stops.COLUMNS
                    tolerance: one.view?.tolerance ?? 0
                }
            }
            // The middle third each way: what the session takes as the card.
            Rectangle {
                objectName: "cardFrame"
                visible: one.carding
                anchors.centerIn: parent
                width: parent.width / 3
                height: parent.height / 3
                color: "transparent"
                border.width: KanteStyle.unit(3)
                border.color: KanteStyle.accentColor
            }
        }
        Loader {
            anchors.fill: parent
            active: one.viewId === "picture"

            sourceComponent: KanteFrameGuide {
                objectName: "frameGuide"
                ratio: one.frameRatio
                sourceRatio: one.pictureRatio
                label: Texts.number(Math.round(one.frameRatio * 100) / 100) + " : 1"
            }
        }
    }
    Loader {
        anchors.fill: parent
        anchors.margins: KanteStyle.unit(8)
        anchors.leftMargin: KanteStyle.unit(8) + one.inset
        // Under the name of the view.
        anchors.topMargin: one.named ? KanteStyle.unit(28) : KanteStyle.unit(8)
        active: one.viewId === "wave"

        sourceComponent: KanteWaveform {
            objectName: "wallWave"
            visible: one.measured
            groundOpacity: one.look.wave_opacity ?? 1
            model: visible ? one.view.profile : []
            bandFrom: -(one.view?.tolerance ?? 0)
            bandTo: one.view?.tolerance ?? 0
            yTitle: Texts.t("ui.light.wave_y")
            xTitle: Texts.t("ui.light.wave_x")
        }
    }
    Loader {
        anchors.right: parent.right
        anchors.rightMargin: KanteStyle.unit(8)
        anchors.verticalCenter: parent.verticalCenter
        active: one.viewId === "false_color" && (one.look.legend ?? true)

        sourceComponent: KanteFalseColorScale {
            objectName: "legend"
            labels: Stops.SCALE
            title: Texts.t("ui.light.stops")
        }
    }
    Text {
        visible: one.named
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.margins: KanteStyle.unit(8)
        text: one.name
        color: KanteStyle.stageTextColor
        font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 0.9)
    }
}
