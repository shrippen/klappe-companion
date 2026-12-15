import QtQuick
import Kante
import Companion.Bridge
import "stops.js" as Stops
import "views.js" as Views

// One analysis view of the meter: the picture with its frame lines, false colour (the wall in
// stops, or a camera maker's scale per pixel), S/W, the waveform or the vectorscope. How it looks
// is the person's choice, kept on the phone (`Light.look`).
//
//   ┌──────────────────────────┐   The sensor's picture lies as the sensor does; turned as a whole
//   │          ┌──────────┐    │   with what lies on it (false colour, S/W, the card), so the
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
    // The picture is cropped to the whole item; otherwise it shows whole, in the room left between
    // the insets and the legend: nothing lies on it (owner, 15.12.2026).
    property bool filled: false
    // Room at the edges for what lies there: a waveform keeps its axes free of it.
    property real insetLeft: 0
    property real insetRight: 0
    property real insetTop: 0
    property real insetBottom: 0
    // The bands of the chosen maker's scale (`Light.bands`), [] for the wall's own.
    property var bands: []
    // The colour chain of the picture view (`Light.chain`): to the LUT's space, then the LUT.
    property var chain: null
    // Counts the traces the camera drew (`FixedCamera.traceNumber`): a new number, a new picture.
    property int traces: 0

    // What the whole picture leaves to the legend on its right.
    readonly property real legendRoom: legendSlot.active ? legendSlot.width + KanteStyle.unit(8) : 0
    readonly property rect free: filled ? Qt.rect(0, 0, width, height)
        : Qt.rect(insetLeft, insetTop, Math.max(0, width - insetLeft - insetRight - legendRoom), Math.max(0, height - insetTop - insetBottom))
    readonly property bool turned: turn % 180 !== 0
    // The picture as the person sees it: 4:3 on its side, 3:4 upright.
    readonly property real pictureRatio: turned ? 1 / Stops.RATIO : Stops.RATIO
    readonly property bool measured: !carding && view !== null
    readonly property real frameRatio: (look.frame_on ?? true) ? (look.frame_ratio ?? 0) : 0
    readonly property bool wall: viewId === "false_color" && bands.length === 0
    readonly property string waveMode: look[Views.waveKey(look)] ?? ""
    readonly property bool wallWave: waveMode === "wall"
    readonly property bool hasPicture: viewId !== "scope" && (viewId !== "wave" || (look.wave_opacity ?? 1) < 1)
    readonly property var legend: bands.map(b => ({
        color: KanteStyle.exposureColor(b.color),
        text: Texts.number(Math.round(b.from * 1000) / 10) + "–" + Texts.number(Math.round(b.to * 1000) / 10) + " %"
    }))

    // What a kept picture shows, as a share of this item: the picture and the legend beside it, or
    // the free room with a trace.
    function shown() {
        const trace = Views.TRACES.includes(one.viewId)
        const box = trace ? one.free : Qt.rect(place.x, place.y, place.width, place.height)
        const left = Math.max(0, box.x)
        const top = Math.max(0, box.y)
        const right = Math.min(one.width, legendSlot.active ? Math.max(box.x + box.width, legendSlot.x + legendSlot.width) : box.x + box.width)
        const bottom = Math.min(one.height, box.y + box.height)
        return Qt.rect(left / one.width, top / one.height, (right - left) / one.width, (bottom - top) / one.height)
    }

    color: KanteStyle.stageColor
    clip: true

    Item {
        id: place

        objectName: "picturePlace"

        x: one.free.x + (one.free.width - width) / 2
        y: one.free.y + (one.free.height - height) / 2
        width: one.filled ? Math.max(one.free.width, one.free.height * one.pictureRatio)
                          : Math.min(one.free.width, one.free.height * one.pictureRatio)
        height: width / one.pictureRatio

        Item {
            anchors.centerIn: parent
            width: one.turned ? parent.height : parent.width
            height: one.turned ? parent.width : parent.height
            rotation: one.turn

            ShaderEffectSource {
                id: live

                objectName: "livePicture"
                anchors.fill: parent
                visible: one.video !== null && one.hasPicture
                sourceItem: one.video
                live: true
            }
            // Each view makes only what it shows.
            Loader {
                anchors.fill: parent
                active: one.wall

                sourceComponent: WallColor {
                    objectName: "wallColor"
                    visible: one.measured
                    values: one.view?.stops ?? []
                    columns: one.view?.columns ?? Stops.COLUMNS
                    tolerance: one.view?.tolerance ?? 0
                }
            }
            Loader {
                anchors.fill: parent
                active: one.viewId === "false_color" && !one.wall && one.video !== null

                sourceComponent: KanteFalseColorLayer {
                    objectName: "pixelColor"
                    source: live
                    bands: one.bands.map(b => ({ from: b.from, to: b.to, color: KanteStyle.exposureColor(b.color) }))
                }
            }
            Loader {
                anchors.fill: parent
                active: one.viewId === "picture" && one.chain !== null && one.video !== null

                sourceComponent: KanteLutLayer {
                    objectName: "lutLayer"
                    source: live
                    decode: "srgb"
                    matrix: one.chain.matrix
                    encode: one.chain.encode
                    lutSource: "file://" + one.chain.strip
                    lutSize: one.chain.size
                }
            }
            Loader {
                anchors.fill: parent
                active: one.viewId === "mono" && one.video !== null

                sourceComponent: KanteMonoLayer {
                    objectName: "monoLayer"
                    source: live
                    weights: Views.MONO_WEIGHTS[one.look.mono ?? "luma"]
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
        anchors.leftMargin: KanteStyle.unit(8) + one.insetLeft
        anchors.rightMargin: KanteStyle.unit(8) + one.insetRight
        anchors.topMargin: KanteStyle.unit(8) + one.insetTop
        anchors.bottomMargin: KanteStyle.unit(8) + one.insetBottom
        active: one.viewId === "wave"

        sourceComponent: one.wallWave ? wallWave : pixelWave
    }
    Component {
        id: wallWave

        KanteWaveform {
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
    // Every pixel's signal, 0 to 100 %, drawn by the camera (`traces`).
    Component {
        id: pixelWave

        KanteWaveform {
            objectName: "pixelWave"
            groundOpacity: one.look.wave_opacity ?? 1
            minValue: 0
            maxValue: 100
            ticks: [0, 50, 100]
            formatter: value => String(value)
            traceSource: one.video !== null ? "image://traces/wave/" + one.traces : ""
            panes: one.waveMode === "parade" ? [Texts.t("ui.light.mono.red"), Texts.t("ui.light.mono.green"), Texts.t("ui.light.mono.blue")] : []
            yTitle: Texts.t("ui.light.wave_signal")
            xTitle: Texts.t("ui.light.wave_x")
        }
    }
    Loader {
        anchors.fill: parent
        anchors.margins: KanteStyle.unit(8)
        anchors.leftMargin: KanteStyle.unit(8) + one.insetLeft
        anchors.rightMargin: KanteStyle.unit(8) + one.insetRight
        anchors.topMargin: KanteStyle.unit(8) + one.insetTop
        anchors.bottomMargin: KanteStyle.unit(8) + one.insetBottom
        active: one.viewId === "scope"

        sourceComponent: KanteVectorscope {
            objectName: "vectorscope"
            traceSource: one.video !== null ? "image://traces/scope/" + one.traces : ""
            gain: (one.look.scope_gain ?? false) ? 2 : 1
            skinLine: one.look.scope_skin ?? true
            barsShown: one.look.scope_targets ?? true
            title: Texts.t("ui.light.view.scope")
            accessibleName: Texts.t("ui.light.view.scope")
        }
    }
    Loader {
        id: legendSlot

        anchors.right: parent.right
        anchors.rightMargin: KanteStyle.unit(8) + one.insetRight
        anchors.verticalCenter: parent.verticalCenter
        // In the middle of what is free: a maker's nine bands are long.
        anchors.verticalCenterOffset: (one.insetTop - one.insetBottom) / 2
        active: one.viewId === "false_color" && (one.look.legend ?? true)

        // On a ground of its own: its title was lost on a bright wall.
        sourceComponent: Rectangle {
            readonly property real pad: KanteStyle.unit(4)

            implicitWidth: scale.implicitWidth + 2 * pad
            implicitHeight: scale.implicitHeight + 2 * pad
            color: Qt.alpha(KanteStyle.stageColor, 0.75)

            KanteFalseColorScale {
                id: scale

                objectName: "legend"
                anchors.centerIn: parent
                labels: Stops.SCALE
                entries: one.legend
                title: one.wall ? Texts.t("ui.light.stops") : Texts.t("ui.light.signal")
            }
        }
    }
}
