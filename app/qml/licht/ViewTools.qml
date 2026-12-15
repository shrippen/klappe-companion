import QtQuick
import Kante
import Companion.Bridge

// The quick switches of one analysis view, over the picture: the frame of the picture, the legend
// of the false colour, the picture behind the waveform; "⋯" opens the view's menu where it has one.
// Not checkable: each shows the saved look, a tap asks for the other state. Only the view's own
// switches are made.
Grid {
    id: tools

    required property string viewId
    property var look: ({})
    // "Picture behind": the waveform's ground half seen through.
    readonly property real through: 0.5

    // `name`: objectName, `key`: the look's key, `on`: shown as on, `next`: the value a tap saves.
    readonly property var switches: {
        const look = tools.look
        if (tools.viewId === "picture") {
            const on = look.frame_on ?? true
            return [{ name: "frameSwitch", key: "frame_on", text: "ui.light.tool.frame", on: on, next: !on }]
        }
        if (tools.viewId === "false_color") {
            const on = look.legend ?? true
            return [{ name: "legendSwitch", key: "legend", text: "ui.light.tool.legend", on: on, next: !on }]
        }
        // Half seen through: the picture shows behind the trace.
        const through = (look.wave_opacity ?? 1) < 1
        return [{ name: "throughSwitch", key: "wave_opacity", text: "ui.light.tool.through", on: through, next: through ? 1 : tools.through }]
    }

    // A switch was turned: the look's key and its new value.
    signal switched(string key, var value)
    signal menu(Item at)

    spacing: KanteStyle.unit(6)

    Repeater {
        model: tools.switches

        KanteOverlayButton {
            required property var modelData

            objectName: modelData.name
            implicitHeight: KanteStyle.unit(48)
            checked: modelData.on
            text: Texts.t(modelData.text)
            onClicked: tools.switched(modelData.key, modelData.next)
        }
    }
    Loader {
        active: tools.viewId === "picture"

        sourceComponent: KanteOverlayButton {
            id: more

            objectName: "frameMenu"
            implicitHeight: KanteStyle.unit(48)
            text: "⋯"
            Accessible.name: Texts.t("ui.light.tool.more")
            onClicked: tools.menu(more)
        }
    }
}
