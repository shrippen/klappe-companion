import QtQuick
import Kante

// The field's name at the start of its chips, in their row: a row of its own for each name took
// the take more than one screen (LF-15). A long one wraps, it never takes more than half.
Text {
    property var row: ({})
    // Δ after the name, where no chip carries it.
    property bool marked: false

    width: Math.min(implicitWidth, (parent?.width ?? 0) / 2)
    height: KanteStyle.unit(48)
    rightPadding: KanteStyle.unit(4)
    verticalAlignment: Text.AlignVCenter
    wrapMode: Text.Wrap
    maximumLineCount: 2
    elide: Text.ElideRight
    text: (row.label ?? "") + (marked && row.changed ? "  Δ" : "")
    color: row.gap ? KanteStyle.warningColor : KanteStyle.mutedTextColor
    font: KanteStyle.labelFont()
}
