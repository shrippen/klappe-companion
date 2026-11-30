import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import "data.js" as Data

// A text: label above, the field in a tile. Saved while typing (at most 0.5 s after the last
// key) and when left (NF-02). The field is shown from the view only while it has no focus,
// so a re-read never moves the cursor.
CutButton {
    id: cell

    property var row: ({})
    property bool big: false
    readonly property string value: row.value ?? ""

    // Who the value is for, as the field's list names it, and who it was when the person
    // began to type: a tap on another splat or take must not move typed text.
    property string owner: ""
    property string editOwner: ""

    signal commit(var value, string owner)

    // Saved while typing (unless `live` is false) and when the field is left.
    property bool live: true

    function save() {
        saveTimer.stop()
        const owner = cell.editOwner !== "" ? cell.editOwner : cell.owner
        cell.editOwner = ""
        if (field.text !== cell.value) {
            cell.commit(field.text, owner)
        }
    }

    implicitHeight: KanteStyle.unit(big ? 72 : 54)
    tappable: false
    edge: row.gap ? KanteStyle.warningColor : (row.changed ? KanteStyle.focusColor : "transparent")
    mark: row.changed ? "Δ" : ""

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: KanteStyle.unit(10)
        anchors.rightMargin: KanteStyle.unit(10)
        spacing: 0

        Text {
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(6)
            text: cell.row.short ?? cell.row.label ?? ""
            elide: Text.ElideRight
            color: cell.row.gap ? KanteStyle.warningColor : KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
        }
        QQC2.TextField {
            id: field

            Layout.fillWidth: true
            Layout.fillHeight: true
            leftPadding: 0
            background: null
            color: KanteStyle.strongTextColor
            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            Accessible.name: cell.row.label ?? ""
            Binding on text {
                when: !field.activeFocus
                value: cell.value
                restoreMode: Binding.RestoreNone
            }
            onTextEdited: {
                if (cell.editOwner === "") {
                    cell.editOwner = cell.owner
                }
                if (cell.live) {
                    saveTimer.restart()
                }
            }
            onEditingFinished: cell.save()
        }
    }
    Timer {
        id: saveTimer

        interval: Data.SAVE_DELAY_MS
        onTriggered: cell.save()
    }
}
