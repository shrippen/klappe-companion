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

    signal commit(var value)

    function save() {
        saveTimer.stop()
        if (field.text !== cell.value) {
            cell.commit(field.text)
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
            onTextEdited: saveTimer.restart()
            onEditingFinished: cell.save()
        }
    }
    Timer {
        id: saveTimer

        interval: Data.SAVE_DELAY_MS
        onTriggered: cell.save()
    }
}
