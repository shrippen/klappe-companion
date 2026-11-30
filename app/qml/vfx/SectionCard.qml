import QtQuick
import QtQuick.Layouts
import Kante

// A card of a page with a head (title and progress) and the rows of the section inside.
Item {
    id: card

    // A section of the view: {title, done, total, complete}; null for a card without progress.
    property var section: null
    property string title: ""
    default property alias rows: body.data

    Layout.fillWidth: true
    implicitHeight: body.implicitHeight + 2 * KanteStyle.unit(12)

    KanteCard {
        anchors.fill: parent
        barColor: card.section && card.section.complete ? KanteStyle.positiveTextColor : "transparent"
    }
    ColumnLayout {
        id: body

        anchors.fill: parent
        anchors.margins: KanteStyle.unit(12)
        spacing: KanteStyle.unit(8)

        SectionHead {
            title: card.section ? card.section.title : card.title
            done: card.section ? card.section.done : 0
            total: card.section ? card.section.total : 0
            complete: card.section ? card.section.complete : false
        }
    }
}
