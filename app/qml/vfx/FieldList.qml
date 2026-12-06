import QtQuick
import Kante
import Companion.Bridge

// The input rows of a list of fields, one per field, in the order given. Each kind has its own
// cell. The rows come from a FieldsModel, so they stay while the view is read again.
//   entityKind + entityId   where an input is saved at once (Vfx.setValue); with no id the
//                           input only emits `edited` (a sheet that saves later)
Flow {
    id: list

    required property FieldsModel fields
    property string entityKind: ""
    property string entityId: ""
    // Whom the inputs are for in a list without `entityId`: `edited` names the owner a value was
    // typed for, also when the list moved on to another one meanwhile.
    property string owner: ""
    // Cells per row for the small kinds; yes/no, choice, lens and filter take a whole row.
    property int columns: 1
    // Large tap targets (reminders, the questions of a new setup).
    property bool big: false

    signal edited(string field, var value, string owner)
    // A value was saved on `target` (an entity of `entityKind`).
    signal saved(string field, string target)
    // The input of a field with presets gained (focused) or lost the focus: the page shows the
    // chips (LF-46) and sets the value through `cell.take(value)`.
    signal suggesting(var row, var cell, bool focused)

    readonly property var wide: ["yes_no", "choice", "lens", "filter", "time"]
    readonly property var cells: ({
        "check": "CheckCell.qml",
        "yes_no": "YesNoCell.qml",
        "text": "TextCell.qml",
        "number": "NumberCell.qml",
        "choice": "ChoiceCell.qml",
        "lens": "LensCell.qml",
        "filter": "FilterCell.qml",
        "time": "TimeCell.qml",
        "distance": "DistanceCell.qml"
    })

    spacing: KanteStyle.unit(6)

    function cellWidth(kind, paired) {
        const n = paired || list.wide.indexOf(kind) >= 0 ? 1 : list.columns
        return Math.floor((list.width - (n - 1) * list.spacing) / n)
    }

    Repeater {
        model: list.fields.model

        Item {
            id: cell

            required property string fid
            required property string json
            readonly property var row: JSON.parse(json)
            readonly property string kind: row.kind.name

            width: list.cellWidth(kind, row.pair ? true : false)
            height: loader.item ? loader.item.implicitHeight : 0

            function send(field, value, owner) {
                if (list.entityId === "") {
                    list.edited(field, value, owner)
                    return
                }
                const target = owner ? owner : list.entityId
                if (Vfx.setValue(list.entityKind, target, field, JSON.stringify(value))) {
                    list.saved(field, target)
                }
            }

            function load() {
                loader.setSource(cell.row.pair ? "PairCell.qml" : list.cells[cell.kind], {
                    "row": Qt.binding(() => cell.row),
                    "big": list.big
                })
            }

            Loader {
                id: loader

                width: parent.width
            }
            Connections {
                target: loader.item
                ignoreUnknownSignals: true

                // `owner`: whom a typed value was for when typing began (text, number, time).
                function onCommit(value, owner) {
                    cell.send(cell.row.id, value, owner)
                }
                function onCommitField(field, value, owner) {
                    cell.send(field, value, owner)
                }
                function onFocusedChanged() {
                    list.suggesting(cell.row, loader.item, loader.item.focused)
                }
            }
            Binding {
                target: loader.item
                property: "owner"
                value: list.entityId !== "" ? list.entityId : list.owner
                when: loader.item !== null && loader.item.owner !== undefined
            }
            Component.onCompleted: cell.load()
            onKindChanged: cell.load()
        }
    }
}
