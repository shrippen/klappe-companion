import QtQuick
import QtQuick.Layouts
import Kante
import "../shell"

// The preset values of the field being typed in (LF-46), as chips in one scrolling row above the
// keyboard. A tap sets the value; the shown field is typed in as before.
Item {
    id: bar

    // The suggestions of the field: [{ value, text }].
    property var suggestions: []

    signal picked(var value)

    implicitHeight: KanteStyle.unit(56)
    visible: suggestions.length > 0

    Rectangle {
        anchors.fill: parent
        color: KanteStyle.sunkenColor
    }
    ListView {
        anchors.fill: parent
        anchors.margins: KanteStyle.unit(4)
        orientation: ListView.Horizontal
        spacing: KanteStyle.unit(6)
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: bar.suggestions

        delegate: CutButton {
            id: chip

            required property var modelData

            height: ListView.view.height
            implicitWidth: Math.max(KanteStyle.unit(64), label.implicitWidth + KanteStyle.unit(28))
            color: KanteStyle.cardColor
            accessibleName: modelData.text
            onClicked: bar.picked(modelData.value)

            Text {
                id: label

                anchors.centerIn: parent
                text: chip.modelData.text
                color: KanteStyle.textColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
            }
        }
    }
}
