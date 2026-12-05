import QtQuick
import QtQuick.Layouts
import Kante

// Two fields of one kind in one row (focus from, to; LF-14): distances, or text in a project
// whose template kept them as text. The second is `row.pair`.
Item {
    id: cell

    property var row: ({})
    property bool big: false
    property string owner: ""

    signal commitField(string field, var value, string owner)

    // The cell of both halves, by the kind of the first.
    readonly property url half: cell.row.kind && cell.row.kind.name === "distance" ? "DistanceCell.qml" : "TextCell.qml"

    implicitHeight: from.implicitHeight

    RowLayout {
        anchors.fill: parent
        spacing: KanteStyle.unit(6)

        Loader {
            id: from

            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Component.onCompleted: setSource(cell.half, { "row": Qt.binding(() => cell.row), "big": cell.big })
        }
        Loader {
            id: to

            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Component.onCompleted: setSource(cell.half, { "row": Qt.binding(() => cell.row.pair ?? ({})), "big": cell.big })
        }
        Binding {
            target: from.item
            property: "owner"
            value: cell.owner
            when: from.item !== null
        }
        Binding {
            target: to.item
            property: "owner"
            value: cell.owner
            when: to.item !== null
        }
        Connections {
            target: from.item

            function onCommit(value, owner) {
                cell.commitField(cell.row.id, value, owner)
            }
        }
        Connections {
            target: to.item

            function onCommit(value, owner) {
                cell.commitField(cell.row.pair.id, value, owner)
            }
        }
    }
}
