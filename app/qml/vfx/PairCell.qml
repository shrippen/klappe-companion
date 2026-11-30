import QtQuick
import QtQuick.Layouts
import Kante

// Two text fields in one row (focus from, to; LF-14). The second is `row.pair`.
Item {
    id: cell

    property var row: ({})
    property bool big: false
    property string owner: ""

    signal commitField(string field, var value, string owner)

    implicitHeight: from.implicitHeight

    RowLayout {
        anchors.fill: parent
        spacing: KanteStyle.unit(6)

        TextCell {
            id: from

            Layout.fillWidth: true
            Layout.preferredWidth: 1
            row: cell.row
            big: cell.big
            owner: cell.owner
            onCommit: (value, owner) => cell.commitField(cell.row.id, value, owner)
        }
        TextCell {
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            row: cell.row.pair ?? ({})
            big: cell.big
            owner: cell.owner
            onCommit: (value, owner) => cell.commitField(cell.row.pair.id, value, owner)
        }
    }
}
