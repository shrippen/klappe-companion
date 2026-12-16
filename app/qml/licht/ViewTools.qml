import QtQuick
import Kante
import Companion.Bridge
import "views.js" as Views

// The quick switches of one analysis view, over the picture (owner, 14.12.2026): the frame of the
// picture, the legend of the false colour, the picture behind the waveform, the vectorscope's
// reach, brightness, skin line and targets, the signal of the waveform and of S/W. The rest is behind the gear
// (`ViewSheet`). Not checkable: each shows the saved look, a tap
// asks for its next state. Only the view's own switches are made. One column beside the picture or
// rows under it, in the `room` there is; what does not fit starts the next.
Flow {
    id: tools

    required property string viewId
    property var look: ({})
    property bool upright: false
    // How high the column or how wide the row may be.
    property real room: 0
    // Switches of the page before the view's own, as `switches` has them (a greenscreen's card).
    property var ahead: []
    // "Picture behind": the waveform's ground half seen through.
    readonly property real through: 0.5

    // `name`: objectName, `key`: the look's key, `text`: its text's key (or `said`: the text itself),
    // `on`: shown as on, `next`: the value a tap saves.
    readonly property var switches: ahead.concat(own)
    readonly property var own: {
        const look = tools.look
        const flip = (name, key, text, on) => ({ name: name, key: key, text: text, on: on, next: !on })
        switch (tools.viewId) {
        case "picture": {
            const frame = flip("frameSwitch", "frame_on", "ui.light.tool.frame", look.frame_on ?? true)
            // The LUT only once one is chosen (Licht's first page).
            return (look.lut ?? null) === null ? [frame] : [frame, flip("lutSwitch", "lut_on", "ui.light.tool.lut", look.lut_on ?? false)]
        }
        case "false_color":
            return [flip("legendSwitch", "legend", "ui.light.tool.legend", look.legend ?? true)]
        case "wave": {
            const seen = (look.wave_opacity ?? 1) < 1
            const key = Views.waveKey(look)
            return Views.offered(Views.WAVE_MODES, look)
                .map(m => ({ name: "wave_" + m, key: key, text: Views.WAVE_NAMES[m], spoken: "ui.light.wave_mode." + m, on: look[key] === m, next: m }))
                .concat([{ name: "throughSwitch", key: "wave_opacity", text: "ui.light.tool.through", on: seen, next: seen ? 1 : tools.through }])
        }
        case "scope":
            return [flip("gainSwitch", "scope_gain", "ui.light.tool.gain", look.scope_gain ?? false),
                    flip("brightSwitch", "scope_bright", "ui.light.tool.bright", look.scope_bright ?? false),
                    flip("skinSwitch", "scope_skin", "ui.light.tool.skin", look.scope_skin ?? true),
                    flip("targetSwitch", "scope_targets", "ui.light.tool.targets", look.scope_targets ?? true)]
        case "mono":
            return Views.MONOS.map(m => ({ name: "mono_" + m, key: "mono", text: "ui.light.mono." + m, on: (look.mono ?? "luma") === m, next: m }))
        }
        return []
    }

    // A switch was turned: the look's key and its new value.
    signal switched(string key, var value)

    // The row as long as its switches, so it stands in the middle.
    readonly property real line: {
        // Over `children`, which says when a switch is made; `itemAt()` does not.
        const buttons = Array.from(tools.children).filter(child => child !== made)
        return Math.max(0, buttons.reduce((sum, one) => sum + one.implicitWidth + spacing, -spacing))
    }

    flow: upright ? Flow.TopToBottom : Flow.LeftToRight
    spacing: KanteStyle.unit(6)
    width: upright ? implicitWidth : room > 0 ? Math.min(line, room) : line
    height: upright && room > 0 ? room : implicitHeight

    Repeater {
        id: made

        model: tools.switches

        KanteOverlayButton {
            required property var modelData

            objectName: modelData.name
            implicitHeight: KanteStyle.unit(48)
            checked: modelData.on
            text: modelData.said ?? Texts.t(modelData.text)
            Accessible.name: Texts.t(modelData.spoken ?? modelData.text)
            onClicked: tools.switched(modelData.key, modelData.next)
        }
    }
}
