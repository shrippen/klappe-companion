import QtQuick
import QtQuick.Layouts
import Kante

// The main actions at the bottom of a page, within reach of one hand (NF-04).
Rectangle {
    id: bar

    default property alias actions: row.data

    color: KanteStyle.cardColor
    implicitHeight: row.implicitHeight + 2 * KanteStyle.unit(8)

    RowLayout {
        id: row

        anchors.fill: parent
        anchors.margins: KanteStyle.unit(8)
        spacing: KanteStyle.unit(8)
    }
}
