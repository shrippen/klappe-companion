import QtQuick
import QtQuick.Layouts
import Kante

// One choice of a few, the chosen one marked: the false colour's maker scale, the waveform's mode.
// Three a row on a phone on its side, so the sheet stays low; two upright, so the words fit.
GridLayout {
    id: list

    // `{ value, text }`, in the order shown.
    property var choices: []
    property string current: ""

    signal chosen(string value)

    columns: width < KanteStyle.unit(420) ? 2 : 3
    columnSpacing: KanteStyle.unit(4)
    rowSpacing: KanteStyle.unit(4)

    Repeater {
        model: list.choices

        KanteButton {
            required property var modelData

            objectName: "choice_" + modelData.value
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Layout.preferredHeight: KanteStyle.unit(48)
            emphasis: modelData.value === list.current ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Quiet
            text: modelData.text
            onClicked: list.chosen(modelData.value)
        }
    }
}
