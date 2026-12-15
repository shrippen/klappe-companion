import QtQuick
import Kante
import Companion.Bridge
import Companion.Platform

// What every page with a live picture has around it, set like a machine (owner, 15.12.2026): a
// wheel that clicks from view to view (Licht) or lens to lens (Sucher), a round shutter, the gear,
// and whether the picture is shown whole (open gate) or cropped to the screen's edge. The picture
// goes inside as children; the page fills `tools`, `status`, `after` and `mode`. Beside the shutter,
// as on every camera, a button opens what it kept.
//
//   on its side (the usual way)                  upright
//   ┌────┬─────────────────────┬─────┐           ┌───────────────┐
//   │ ‹  │tools                │  ⚙  │           │ ‹ OPEN  mode ⚙│
//   │╔══╗│      picture        │kept │           │    picture    │
//   │║▸ ║│                     │ (◉) │           │     tools     │
//   │╚══╝│                     │after│           │     status    │
//   │OPEN│       status        │mode │           │   ═══ ▴ ═══   │
//   └────┴─────────────────────┴─────┘           │kept (◉)  after│
//                                                └───────────────┘
// Filled, the picture takes the whole window and the same controls lie on it.
Item {
    id: frame

    // The wheel: its options in short, their names for a screen reader, the one chosen.
    property var names: []
    property var spoken: names
    property int currentIndex: 0
    // Or a wheel that turns freely, as a zoom lens: `{ from, to, marks }`, and where it stands.
    property var zoom: null
    property real zoomValue: 0
    property bool filled: false
    // What the shutter does, for a screen reader.
    property string shutterText: ""
    property bool shutterEnabled: true
    // The picture is being made: whoever leaves now goes once it is written, as the camera and what
    // the page knows of the picture (its location) are needed until then. Some frames only.
    property bool busy: false
    property color shutterTone: KanteStyle.stageTextColor
    property Component tools: null
    property Component status: null
    property Component after: null
    property Component mode: null
    default property alias picture: stage.data

    readonly property bool lying: width > height
    readonly property real gap: KanteStyle.unit(8)
    // What lies on the picture's area, for a view that must not be covered (a waveform's axes).
    readonly property real insetLeft: (frame.lying ? (frame.filled ? frame.leftBar : 0) + frame.over(toolsSlot.width) : 0)
    readonly property real insetRight: frame.filled && frame.lying ? frame.rightBar : 0
    readonly property real insetTop: frame.filled && !frame.lying ? frame.topBar : 0
    readonly property real insetBottom: frame.lying ? frame.over(statusSlot.height) : frame.filled ? frame.bottomBar : 0

    // How high (on its side) or wide the tools may be.
    readonly property real toolsRoom: lying ? height - 2 * gap - over(statusSlot.height) : width - 2 * gap
    readonly property real leftBar: wheel.width + 2 * gap
    readonly property real rightBar: Math.max(shutter.width, kept.width, afterSlot.width, modeSlot.width) + 2 * gap
    readonly property real topBar: back.height + 2 * gap
    readonly property real bottomBar: height - shutterTop + over(wheel.height) + over(statusSlot.height) + over(toolsSlot.height) + gap
    readonly property real shutterTop: height - shutter.height - 2 * gap

    signal turned(int index)
    signal zoomed(real value)
    signal shot()
    signal leaveAsked()
    signal settings()
    signal keptAsked()
    signal fillAsked(bool filled)

    // What to do once the picture is written, null for nothing.
    property var next: null
    readonly property bool leaving: next !== null

    function whenWritten(what) {
        if (frame.busy) {
            frame.next = what
            return
        }
        what()
    }
    // The picture was lost: whoever was leaving stays and reads it.
    function stay() {
        frame.next = null
    }
    onBusyChanged: {
        const what = frame.next
        if (frame.busy || what === null) {
            return
        }
        frame.next = null
        what()
    }

    // The room something takes, with its gap; none when it is empty.
    function over(size) {
        return size > 0 ? size + gap : 0
    }

    Rectangle {
        anchors.fill: parent
        color: KanteStyle.stageColor
    }
    Item {
        id: stage

        objectName: "stage"
        x: frame.filled || !frame.lying ? 0 : frame.leftBar
        y: frame.filled || frame.lying ? 0 : frame.topBar
        width: frame.width - (frame.filled || !frame.lying ? 0 : frame.leftBar + frame.rightBar)
        height: Math.max(0, frame.height - (frame.filled || frame.lying ? 0 : frame.topBar + frame.bottomBar))
        clip: true
    }

    KanteOverlayButton {
        id: back

        objectName: "backButton"
        x: frame.gap
        y: frame.gap
        minHeight: KanteStyle.unit(48)
        width: frame.lying ? wheel.width : implicitWidth
        text: "‹"
        font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.8)
        Accessible.name: Texts.t("ui.back")
        onClicked: frame.whenWritten(frame.leaveAsked)
    }
    // The room of the wheel, whichever is in it.
    Item {
        id: wheel

        x: frame.lying ? frame.gap : (frame.width - width) / 2
        y: frame.lying ? back.y + back.height + frame.gap : frame.shutterTop - frame.gap - height
        width: frame.lying ? detents.implicitWidth : Math.min(detents.implicitWidth, frame.width - 2 * frame.gap)
        height: frame.lying ? frame.height - back.height - fill.height - 4 * frame.gap : detents.implicitHeight

        KanteDetentWheel {
            id: detents

            objectName: "wheel"
            anchors.fill: parent
            visible: frame.zoom === null
            orientation: frame.lying ? Qt.Vertical : Qt.Horizontal
            // Upright five options lie side by side, as far as the window lets them.
            stepSize: frame.lying ? Math.max(48, KanteStyle.unit(48)) : KanteStyle.unit(72)
            names: frame.names
            spoken: frame.spoken
            // Not a plain binding: turned, the wheel sets it itself, and two fingers change it too.
            Binding on currentIndex { value: frame.currentIndex }
            onActivated: index => frame.turned(index)
            onGrain: Platform.feel(Platform.Touch.Grain)
            onDetent: Platform.feel(Platform.Touch.Detent)
            onStopped: Platform.feel(Platform.Touch.Stop)
        }
        Loader {
            anchors.fill: parent
            active: frame.zoom !== null

            sourceComponent: KanteZoomWheel {
                objectName: "zoomWheel"
                orientation: frame.lying ? Qt.Vertical : Qt.Horizontal
                from: frame.zoom?.from ?? 1
                to: frame.zoom?.to ?? 2
                marks: frame.zoom?.marks ?? []
                format: v => Texts.number(Math.round(v * 10) / 10)
                Binding on value { value: frame.zoomValue }
                onMoved: value => frame.zoomed(value)
                onGrain: Platform.feel(Platform.Touch.Grain)
                onDetent: Platform.feel(Platform.Touch.Detent)
                onStopped: Platform.feel(Platform.Touch.Stop)
            }
        }
    }
    KanteOverlayButton {
        id: fill

        objectName: "fillButton"
        x: frame.lying ? frame.gap : back.x + back.width + frame.gap
        y: frame.lying ? frame.height - height - frame.gap : frame.gap
        minHeight: KanteStyle.unit(48)
        width: frame.lying ? wheel.width : implicitWidth
        text: Texts.t(frame.filled ? "ui.camera.fill" : "ui.camera.open")
        Accessible.name: Texts.t(frame.filled ? "ui.camera.fill_spoken" : "ui.camera.open_spoken")
        onClicked: frame.fillAsked(!frame.filled)
    }
    KanteOverlayButton {
        id: gear

        objectName: "gearButton"
        x: frame.width - width - frame.gap - (frame.lying ? (frame.rightBar - 2 * frame.gap - width) / 2 : 0)
        y: frame.gap
        minHeight: KanteStyle.unit(48)
        text: Texts.t("ui.camera.settings")
        sign: KanteGear {}
        onClicked: frame.settings()
    }
    KanteShutterButton {
        id: shutter

        objectName: "shutter"
        x: frame.lying ? frame.width - frame.rightBar / 2 - width / 2 : (frame.width - width) / 2
        y: frame.lying ? (frame.height - height) / 2 : frame.shutterTop
        text: frame.shutterText
        enabled: frame.shutterEnabled
        tone: frame.shutterTone
        onClicked: {
            Platform.feel(Platform.Touch.Shutter)
            frame.shot()
        }
    }
    KanteOverlayButton {
        id: kept

        objectName: "keptButton"

        x: frame.lying ? shutter.x + (shutter.width - width) / 2 : (shutter.x - width) / 2
        y: frame.lying ? shutter.y - frame.gap - height : shutter.y + (shutter.height - height) / 2
        minHeight: KanteStyle.unit(48)
        text: Texts.t("ui.camera.kept")
        Accessible.name: Texts.t("ui.camera.kept_spoken")
        onClicked: frame.whenWritten(frame.keptAsked)
    }
    Loader {
        id: afterSlot

        x: frame.lying ? shutter.x + (shutter.width - width) / 2 : (frame.width + shutter.x + shutter.width - width) / 2
        y: frame.lying ? shutter.y + shutter.height + frame.gap : shutter.y + (shutter.height - height) / 2
        sourceComponent: frame.after
    }
    Loader {
        id: modeSlot

        x: frame.lying ? shutter.x + (shutter.width - width) / 2 : gear.x - frame.gap - width
        y: frame.lying ? frame.height - height - frame.gap : frame.gap
        sourceComponent: frame.mode
    }
    Loader {
        id: toolsSlot

        x: frame.lying ? frame.leftBar : (frame.width - width) / 2
        y: frame.lying ? frame.gap : statusSlot.y - (statusSlot.height > 0 ? frame.gap : 0) - height
        sourceComponent: frame.tools
    }
    // Its room is what it needs at rest (`implicitHeight`); what it shows more lies over the rest.
    Loader {
        id: statusSlot

        readonly property real room: frame.lying ? frame.width - frame.leftBar - frame.rightBar : frame.width - 2 * frame.gap

        x: frame.lying ? frame.leftBar + (room - width) / 2 : frame.gap
        y: frame.lying ? frame.height - height - frame.gap : wheel.y - frame.gap - height
        width: room
        sourceComponent: frame.status
    }
}
