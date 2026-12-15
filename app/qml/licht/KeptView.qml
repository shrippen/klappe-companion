import QtQuick
import Kante
import Companion.Bridge
import "../shell"
import "stops.js" as Stops

// The card Licht keeps: the camera's plain picture beside the view (owner, 15.12.2026), so one
// sees later which part of the set was green or pink. A picture view without a LUT is the plain
// picture already and stands alone. The whole picture of the sensor, however the screen crops it.
StillCard {
    id: kept

    required property string viewId
    property var look: ({})
    property var view: null
    property Item video: null
    property int turn: 0
    property var bands: []
    property var chain: null
    property int traces: 0
    // The shorter side of a picture.
    property real side: 0

    readonly property bool turned: kept.turn % 180 !== 0
    readonly property size whole: kept.turned ? Qt.size(kept.side, kept.side * Stops.RATIO) : Qt.size(kept.side * Stops.RATIO, kept.side)
    readonly property bool paired: kept.viewId !== "picture" || kept.chain !== null
    // A waveform's columns are the picture's: it lies under it. A vectorscope is as wide as high.
    readonly property real waveShare: 0.45
    readonly property size seenSize: {
        switch (kept.viewId) {
        case "wave":
            return Qt.size(kept.whole.width, kept.whole.width * kept.waveShare)
        case "scope":
            return Qt.size(kept.side, kept.side)
        default:
            return kept.whole
        }
    }
    readonly property bool colored: kept.viewId === "false_color"
    readonly property bool wall: kept.colored && kept.bands.length === 0

    columns: kept.viewId === "wave" || (kept.viewId === "scope" && kept.turned) ? 1 : 2
    scaleTitle: !kept.colored ? "" : kept.wall ? Texts.t("ui.light.stops") : Texts.t("ui.light.signal_from")
    scaleLabels: Stops.SCALE
    scaleEntries: kept.bands.map(b => ({
        color: KanteStyle.exposureColor(b.color),
        text: Texts.number(Math.round(b.from * 1000) / 10)
    }))

    AnalysisView {
        objectName: "keptPlain"
        visible: kept.paired
        width: kept.whole.width
        height: kept.whole.height
        viewId: "picture"
        look: ({ frame_on: false })
        video: kept.video
        turn: kept.turn
    }
    AnalysisView {
        objectName: "keptSeen"
        width: kept.seenSize.width
        height: kept.seenSize.height
        viewId: kept.viewId
        // The legend is in the line, the picture beside: neither lies on the view.
        look: Object.assign({}, kept.look, { legend: false, wave_opacity: 1 })
        view: kept.view
        video: kept.video
        turn: kept.turn
        bands: kept.bands
        chain: kept.chain
        traces: kept.traces
    }
}
