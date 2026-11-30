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
    // Cells per row for the small kinds; yes/no, choice and lens take a whole row.
    property int columns: 1
    // Large tap targets (reminders, the questions of a new setup).
    property bool big: false
    // "2026-12-03": the date a time field starts with while it has no time.
    property string defaultDate: ""

    signal edited(string field, var value)

    readonly property var wide: ["yes_no", "choice", "lens", "time"]
    readonly property var cells: ({
        "check": "CheckCell.qml",
        "yes_no": "YesNoCell.qml",
        "text": "TextCell.qml",
        "number": "NumberCell.qml",
        "choice": "ChoiceCell.qml",
        "lens": "LensCell.qml",
        "time": "TimeCell.qml"
    })

    spacing: KanteStyle.unit(6)

    function cellWidth(kind) {
        const n = list.wide.indexOf(kind) >= 0 ? 1 : list.columns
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

            width: list.cellWidth(kind)
            height: loader.item ? loader.item.implicitHeight : 0

            function load() {
                loader.setSource(list.cells[cell.kind], {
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
                    if (list.entityId === "") {
                        list.edited(cell.row.id, value)
                        return
                    }
                    const target = owner ? owner : list.entityId
                    Vfx.setValue(list.entityKind, target, cell.row.id, JSON.stringify(value))
                }
            }
            Binding {
                target: loader.item
                property: "defaultDate"
                value: list.defaultDate
                when: loader.item !== null && loader.item.defaultDate !== undefined
            }
            Binding {
                target: loader.item
                property: "owner"
                value: list.entityId
                when: loader.item !== null && loader.item.owner !== undefined
            }
            Component.onCompleted: cell.load()
            onKindChanged: cell.load()
        }
    }
}
