import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"

// The checks of the setup, one to a row with its tick; a tap turns it. Two side by side where there
// is room. On the list's page and in the sheet after the first wall kept.
GridLayout {
    id: list

    // `[{id, name, done}]` (`Light.homeView`).
    property var checks: []

    columns: width < KanteStyle.unit(560) ? 1 : 2
    columnSpacing: KanteStyle.unit(8)
    // Close enough that all seven fit a phone on its side.
    rowSpacing: KanteStyle.unit(4)

    Repeater {
        model: list.checks

        CutButton {
            id: check

            required property var modelData

            objectName: "lightCheck"
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            color: modelData.done ? KanteStyle.tint2Color : KanteStyle.cardColor
            accessibleName: modelData.name
            Accessible.checkable: true
            Accessible.checked: modelData.done
            onClicked: Light.toggleCheck(check.modelData.id)

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: KanteStyle.unit(12)
                anchors.rightMargin: KanteStyle.unit(12)
                spacing: KanteStyle.unit(10)

                Text {
                    text: check.modelData.done ? "✓" : "○"
                    color: check.modelData.done ? KanteStyle.accentColor : KanteStyle.mutedTextColor
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize * 1.3, true)
                }
                Text {
                    Layout.fillWidth: true
                    text: check.modelData.name
                    wrapMode: Text.Wrap
                    maximumLineCount: 2
                    elide: Text.ElideRight
                    color: KanteStyle.textColor
                    font: KanteStyle.defaultFont
                }
            }
        }
    }
}
