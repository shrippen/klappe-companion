import QtQuick
import QtQuick.Layouts
import Kante
import "../shell"

// What the input cells (text, number, distance, time) share: the tile with the label above,
// the warning colour for a gap, the signs for changed (Δ) and carried over (=), saving while
// typing, and the field's text, which a re-read of the data never overwrites while the field
// has the focus (the cursor stays). A kind gives its input as the children and the field in
// `editor`.
CutButton {
    id: frame

    property var row: ({})
    property bool big: false
    // The field the person types in; its text is `shownText` while it has no focus.
    property Item editor: null
    property string shownText: ""
    // The label's objectName, for the tests.
    property string labelName: ""
    // "=": carried over from the take before, not typed here yet (QA Q4-12).
    property bool showCarried: false
    property real labelTop: KanteStyle.unit(6)
    property real rightMargin: KanteStyle.unit(8)
    // The sign stands close to the side, so the label keeps its room in a narrow cell.
    markMargin: KanteStyle.unit(6)
    readonly property bool focused: editor !== null && editor.activeFocus
    readonly property alias typing: typing

    // Who the value is for, as the field's list names it.
    property string owner: ""
    // Saved while typing (unless `live` is false) and when the field is left.
    property bool live: true

    signal due

    // A button at the right end, as high as the cell; `rightMargin` leaves its room.
    property alias side: beside.data
    // The children of a cell are the input below the label.
    default property alias input: column.data

    implicitHeight: KanteStyle.unit(big ? 72 : 48)
    tappable: false
    edge: row.gap ? KanteStyle.warningColor : (row.changed ? KanteStyle.focusColor : "transparent")
    mark: row.changed ? "Δ" : (showCarried && row.carried === true ? "=" : "")
    markColor: showCarried && !row.changed ? KanteStyle.mutedTextColor : KanteStyle.focusColor

    content: [
        ColumnLayout {
            id: column

            anchors.fill: parent
            anchors.leftMargin: KanteStyle.unit(8)
            anchors.rightMargin: frame.rightMargin
            spacing: 0

            Text {
                objectName: frame.labelName
                Layout.fillWidth: true
                Layout.topMargin: frame.labelTop
                Layout.rightMargin: frame.mark !== "" ? Math.max(0, frame.markMargin + KanteStyle.unit(10) - frame.rightMargin) : 0
                text: frame.row.short ?? frame.row.label ?? ""
                elide: Text.ElideRight
                color: frame.row.gap ? KanteStyle.warningColor : KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
            }
        },
        Item {
            id: beside

            anchors.fill: parent
        },
        Binding {
            target: frame.editor
            property: "text"
            when: frame.editor !== null && !frame.editor.activeFocus
            value: frame.shownText
            restoreMode: Binding.RestoreNone
        },
        SaveWhileTyping {
            id: typing

            owner: frame.owner
            live: frame.live
            onDue: frame.due()
        }
    ]
}
