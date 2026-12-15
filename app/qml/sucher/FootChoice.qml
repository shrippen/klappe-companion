import QtQuick
import Kante
import Companion.Bridge
import "../shell/data.js" as Data

// What the line under a still says, each on or off.
Flow {
    id: foot

    // `[{key, name, shown}]`.
    property var fields: []

    signal changed()

    function read() {
        foot.fields = Data.parse(Sucher.footFields()) ?? []
    }
    function toggle(key) {
        const next = foot.fields.filter(f => f.shown !== (f.key === key)).map(f => f.key)
        if (Sucher.setFootFields(JSON.stringify(next))) {
            foot.read()
            foot.changed()
        }
    }

    spacing: KanteStyle.unit(6)
    Component.onCompleted: foot.read()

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
}
