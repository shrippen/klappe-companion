import QtQuick
import Kante
import Companion.Bridge
import "views.js" as Views

// The quick switches of one analysis view, over the picture (owner, 14.12.2026): the frame of the
// picture, the legend of the false colour, the picture behind the waveform, the vectorscope's
// reach, brightness, skin line and targets, the channel of S/W; "⋯" opens the view's menu (the
// frame, the maker's scale, the waveform's mode). Not checkable: each shows the saved look, a tap
// asks for its next state. Only the view's own switches are made.
Grid {
    id: tools

    required property string viewId
    property var look: ({})
    // "Picture behind": the waveform's ground half seen through.
    readonly property real through: 0.5

    // `name`: objectName, `key`: the look's key, `on`: shown as on, `next`: the value a tap saves.
    readonly property var switches: {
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
            return [{ name: "throughSwitch", key: "wave_opacity", text: "ui.light.tool.through", on: seen, next: seen ? 1 : tools.through }]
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
    // Which views have a menu.
    readonly property bool hasMenu: ["picture", "false_color", "wave"].includes(tools.viewId)

    // A switch was turned: the look's key and its new value.
    signal switched(string key, var value)
    // "⋯" of the view: its id and the button to open the menu at.
    signal menu(string viewId, Item at)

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
        active: tools.hasMenu

        sourceComponent: KanteOverlayButton {
            id: more

            objectName: "viewMenu"
            implicitHeight: KanteStyle.unit(48)
            text: "⋯"
            Accessible.name: Texts.t("ui.light.tool.more")
            onClicked: tools.menu(tools.viewId, more)
        }
    }
}
