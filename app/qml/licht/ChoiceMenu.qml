import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge

// A view's menu of one choice: the false colour's maker scale, the waveform's mode. The chosen
// value is marked; a tap chooses and closes.
KantePopover {
    id: menu

    // `{ value, text }`, in the order shown.
    property var choices: []
    property string current: ""

    signal chosen(string value)

    ColumnLayout {
        spacing: KanteStyle.unit(4)

        Repeater {
            model: menu.choices

            KanteButton {
                required property var modelData

                objectName: "choice_" + modelData.value
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                emphasis: modelData.value === menu.current ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Quiet
                text: modelData.text
                onClicked: {
                    menu.chosen(modelData.value)
                    menu.close()
                }
            }
        }
    }
}
