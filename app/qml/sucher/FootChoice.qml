import QtQuick
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell/data.js" as Data

// What the line under a still says, each on or off.
Flow {
    id: foot

    // `[{key, name, shown}]`.
    property var fields: []
    // The person refused the position: the line will not have it.
    property bool refused: false

    signal changed()

    function read() {
        const all = Data.parse(Sucher.footFields()) ?? []
        foot.fields = all.filter(f => f.key !== "position" || Position.available)
    }
    function toggle(key) {
        const next = foot.fields.filter(f => f.shown !== (f.key === key)).map(f => f.key)
        if (Sucher.setFootFields(JSON.stringify(next))) {
            foot.read()
            foot.changed()
        }
        if (key !== "position") {
            return
        }
        foot.refused = false
        if (next.includes(key)) {
            Position.ask()
        }
    }

    spacing: KanteStyle.unit(6)
    Component.onCompleted: foot.read()

    Connections {
        target: Position

        function onAnswered(granted) { foot.refused = !granted }
    }
    Repeater {
        model: foot.fields

        KanteChip {
            required property var modelData

            objectName: "foot_" + modelData.key
            height: KanteStyle.unit(48)
            checkable: true
            checked: modelData.shown
            text: modelData.name
            onClicked: foot.toggle(modelData.key)
        }
    }
    Text {
        objectName: "positionRefused"
        visible: foot.refused
        width: foot.width
        wrapMode: Text.Wrap
        text: Texts.t("ui.sucher.position_refused")
        color: KanteStyle.warningColor
        font: KanteStyle.defaultFont
    }
}
