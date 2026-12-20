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
    // Cells per row for the small kinds; a kind with `whole_row` takes a whole row, a pair up to
    // three cells (a fourth field stands beside it).
    property int columns: 1
    readonly property int pairCells: 3
    // What a small cell keeps beside its label: the margin before it and the sign (CellFrame).
    readonly property real besideLabel: KanteStyle.unit(24)
    // Large tap targets (reminders, the questions of a new setup).
    property bool big: false

    signal edited(string field, var value, string owner)
    // A value was saved on `target` (an entity of `entityKind`).
    signal saved(string field, string target)
    // The input of a field with presets gained (focused) or lost the focus: the page shows the
    // chips (LF-46) and sets the value through `cell.take(value)`.
    signal suggesting(var row, var cell, bool focused)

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

    function cellWidth(row) {
        // Down to a pixel of the screen, so the last cell ends where the rows above do.
        const pixels = Screen.devicePixelRatio
        const one = Math.floor((list.width - (list.columns - 1) * list.spacing) / list.columns * pixels) / pixels
        // Two names cut at the same word read the same ("Focus ring…"): a long one takes two cells.
        const long = names.advanceWidth(row.short ?? row.label ?? "") > one - list.besideLabel
        // A distance has its button for infinity beside the number.
        const small = long || row.kind.name === "distance" ? Math.min(list.columns, 2) : 1
        const cells = row.kind.whole_row ? list.columns : row.pair ? Math.min(list.columns, list.pairCells) : small
        return cells === list.columns ? list.width : cells * one + (cells - 1) * list.spacing
    }

    FontMetrics {
        id: names

        font: KanteStyle.labelFont()
    }
    Repeater {
        model: list.fields.model

        Item {
            id: cell

            required property string fid
            required property string json
            readonly property var row: JSON.parse(json)
            readonly property string kind: row.kind.name

            width: list.cellWidth(row)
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
                const props = {
                    "row": Qt.binding(() => cell.row),
                    "big": list.big
                }
                if (!cell.row.pair) {
                    loader.setSource(list.cells[cell.kind], props)
                    return
                }
                // Both halves of a pair are of the first one's kind.
                props.half = list.cells[cell.kind]
                loader.setSource("PairCell.qml", props)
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
