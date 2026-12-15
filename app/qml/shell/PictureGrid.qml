import QtQuick
import QtQuick.Layouts
import Kante

// Tiles as many a row as fit, two at least: two on a phone upright, more on its side.
GridLayout {
    id: grid

    readonly property int tileWidth: KanteStyle.unit(170)

    Layout.fillWidth: true
    columns: Math.max(2, Math.floor((width + columnSpacing) / (grid.tileWidth + columnSpacing)))
    columnSpacing: KanteStyle.unit(6)
    rowSpacing: KanteStyle.unit(6)
    uniformCellWidths: true
}
