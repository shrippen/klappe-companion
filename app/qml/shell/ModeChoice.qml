import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge

// What Licht is for: a plain monitor, or a monitor that measures a greenscreen. Two tiles, each
// with what it does.
GridLayout {
    id: modes

    property bool greenscreen: false

    signal chosen(bool greenscreen)

    columns: width < KanteStyle.unit(420) ? 1 : 2
    columnSpacing: KanteStyle.unit(8)
    rowSpacing: KanteStyle.unit(8)

    Repeater {
        model: ["monitor", "greenscreen"]

        KanteOptionTile {
            required property string modelData
            readonly property bool green: modelData === "greenscreen"

            objectName: "mode_" + modelData
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            checked: green === modes.greenscreen
            text: Texts.t("ui.light.mode." + modelData)
            hint: Texts.t("ui.light.mode_hint." + modelData)
            onClicked: modes.chosen(green)
        }
    }
}
