import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import "../shell"

// One of a fixed set of values, as chips. Tapping the chosen one again clears it.
ColumnLayout {
    id: cell

    property var row: ({})
    property bool big: false
    readonly property var options: row.kind ? row.kind.options : []

    signal commit(var value)

    spacing: KanteStyle.unit(4)

    Text {
        Layout.fillWidth: true
        text: cell.row.label ?? ""
        elide: Text.ElideRight
        color: cell.row.gap ? KanteStyle.warningColor : KanteStyle.mutedTextColor
        font: KanteStyle.labelFont()
    }
    Flow {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(6)

        Repeater {
            model: cell.options

            CutButton {
                id: chip

                required property var modelData
                readonly property bool chosen: cell.row.value === modelData.value

                implicitHeight: KanteStyle.unit(48)
                implicitWidth: label.implicitWidth + KanteStyle.unit(28)
                color: chosen ? KanteStyle.primaryColor : KanteStyle.cardColor
                edge: !chosen && cell.row.changed ? KanteStyle.focusColor : "transparent"
                accessibleName: modelData.text
                onClicked: cell.commit(chosen ? null : modelData.value)

                Text {
                    id: label

                    anchors.centerIn: parent
                    text: (chip.chosen && cell.row.changed ? "Δ " : "") + chip.modelData.text
                    color: chip.chosen ? KanteStyle.primaryTextColor : KanteStyle.textColor
                    font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
                }
            }
        }
    }
}
