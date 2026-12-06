import QtQuick
import QtQuick.Layouts
import Kante
import "../shell"

// The preset values of the field being typed in (LF-46), as chips in one scrolling row above the
// keyboard. A tap sets the value; the shown field is typed in as before. A page wires it once:
// `onSuggesting: (row, cell, focused) => bar.follow(row, cell, focused)` on each FieldList.
Item {
    id: bar

    // The field being typed in, when it has presets: its row and its cell.
    property var row: null
    property var cell: null
    // The suggestions of the field: [{ value, text }].
    property var suggestions: row ? row.suggestions : []

    // Counts the fields that gained the focus, so a late "lost" does not hide a newer field.
    property int turn: 0

    // The input of a field gained or lost the focus: show its presets, or hide them. Hidden only
    // after the event: a tap on a chip takes the focus from the field before the tap is
    // reported, and the chip must still be there to set the value.
    function follow(row, cell, focused) {
        if (focused) {
            bar.turn++
            bar.row = row
            bar.cell = cell
            return
        }
        const turn = bar.turn
        Qt.callLater(() => {
            if (bar.turn !== turn || !bar.row || bar.row.id !== row.id) {
                return
            }
            bar.row = null
            bar.cell = null
        })
    }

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
            onClicked: bar.cell.take(modelData.value)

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
