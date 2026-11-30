import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// A check (an Osmo that ran, a reminder): the whole tile is the tap target, one tap sets or
// clears it (NF-04). A changed value (LF-12) and a missing one carry a sign and a bar, not
// colour alone.
CutButton {
    id: cell

    property var row: ({})
    property bool big: false
    readonly property bool on: row.value === true

    signal commit(var value)

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    implicitHeight: KanteStyle.unit(big ? 56 : 48)
    color: on ? KanteStyle.tint2Color : KanteStyle.cardColor
    edge: row.gap ? KanteStyle.warningColor : (row.changed ? KanteStyle.focusColor : "transparent")
    mark: row.changed ? "Δ" : ""
    accessibleName: row.label
    onClicked: cell.commit(!cell.on)

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: KanteStyle.unit(12)
        anchors.rightMargin: KanteStyle.unit(12)
        spacing: KanteStyle.unit(10)

        Text {
            text: cell.on ? "✓" : "○"
            color: cell.on ? KanteStyle.accentColor : KanteStyle.mutedTextColor
            font: KanteStyle.monoFont(Math.round(KanteStyle.defaultFont.pointSize * 1.3), true)
        }
        QQC2.Label {
            Layout.fillWidth: true
            text: cell.row.label ?? ""
            wrapMode: Text.Wrap
            maximumLineCount: 2
            elide: Text.ElideRight
            color: cell.on ? KanteStyle.strongTextColor : KanteStyle.textColor
        }
        Text {
            visible: cell.row.gap === true
            text: cell.tr("ui.missing")
            color: KanteStyle.warningColor
            font: KanteStyle.labelFont()
        }
    }
}
