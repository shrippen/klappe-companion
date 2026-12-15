import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Platform

// A picture to keep, with a line under it that says how it was made (owner, 15.12.2026: nothing
// lies on the picture, and the list still shows what it is). The page puts one picture or two
// inside, already sized, and the words of the session (`Foot`); the card draws itself once and
// becomes the file. The same on every system: no drawing in C++.
//
//   ┌──────────────┬──────────────┐
//   │   picture    │  evaluation  │   `columns` 1 puts them one below the other
//   ├──────────────┴──────────────┤
//   │ Falschfarbe  ARRI  ▒▒▒  Film│   large: what it is; its scale; where and when
//   └─────────────────────────────┘
//
// It must be drawn to be taken, so the page lays it where the person does not see it, under its
// opaque ground (`z: -1` in a Rectangle), and drops it once `written`.
Rectangle {
    id: card

    default property alias pictures: place.data
    property int columns: 2
    // `{title, sub, more, place, when}`.
    property var foot: ({})
    // The scale the picture's colours follow (`KanteFalseColorScale`), no title: none.
    property string scaleTitle: ""
    property var scaleLabels: []
    property var scaleEntries: []

    // The line is laid out on a picture this long and grows with it: as readable on every one.
    readonly property int designSide: KanteStyle.unit(704)
    // But it is never narrower than its words need, however high the card is.
    readonly property int designWidth: KanteStyle.unit(500)
    // So many frames until the pictures inside, each drawn from another, show.
    readonly property int settleFrames: 4

    // The file in the outbox; empty when it could not be written.
    signal written(string file)

    objectName: "stillCard"
    width: place.width
    height: place.height + line.height * line.scale
    color: KanteStyle.stageColor

    FrameAnimation {
        running: true
        onTriggered: {
            if (currentFrame < card.settleFrames) {
                return
            }
            stop()
            if (!card.grabToImage(result => card.written(Platform.keepStill(result.image)))) {
                card.written("")
            }
        }
    }

    Grid {
        id: place

        objectName: "stillPictures"
        columns: card.columns
        spacing: KanteStyle.unit(2)
    }

    component Word: Text {
        visible: text !== ""
        Layout.fillWidth: true
        // Smaller before it is cut.
        fontSizeMode: Text.HorizontalFit
        minimumPointSize: KanteStyle.defaultFont.pointSize * 0.6
        elide: Text.ElideRight
        color: KanteStyle.stageTextColor
        // Not the mono font: it lacks the third of "±⅓ Blende".
        font.family: KanteStyle.defaultFont.family
        font.pointSize: KanteStyle.defaultFont.pointSize
        font.bold: true
    }
    component Aside: Word {
        color: Qt.alpha(KanteStyle.stageTextColor, 0.7)
        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize * 0.9, false)
    }

    Item {
        id: line

        readonly property real margin: KanteStyle.unit(12)
        readonly property real inner: width - 2 * margin
        // Beside the words where there is room, else on a line of its own.
        readonly property bool wide: inner >= title.implicitWidth + said.implicitWidth + where.implicitWidth + rule.implicitWidth + 3 * words.columnSpacing

        objectName: "stillLine"
        y: place.height
        width: card.width / scale
        height: words.implicitHeight + 2 * KanteStyle.unit(10)
        scale: Math.min(Math.max(place.width, place.height) / card.designSide, card.width / card.designWidth)
        transformOrigin: Item.TopLeft

        Rectangle {
            width: parent.width
            height: KanteStyle.unit(2)
            color: KanteStyle.accentColor
        }
        GridLayout {
            id: words

            x: line.margin
            anchors.verticalCenter: parent.verticalCenter
            width: line.inner
            columns: 4
            columnSpacing: KanteStyle.unit(14)
            rowSpacing: KanteStyle.unit(8)

            Text {
                id: title

                objectName: "stillTitle"
                Layout.row: 0
                Layout.column: 0
                text: card.foot.title ?? ""
                color: KanteStyle.stageTextColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 2.2)
            }
            ColumnLayout {
                id: said

                Layout.row: 0
                Layout.column: 1
                Layout.fillWidth: true
                spacing: 0

                Word {
                    objectName: "stillSub"
                    text: card.foot.sub ?? ""
                }
                Aside {
                    objectName: "stillMore"
                    text: card.foot.more ?? ""
                }
            }
            ColumnLayout {
                id: where

                Layout.fillWidth: true
                Layout.row: 0
                Layout.column: 3
                spacing: 0

                Word {
                    objectName: "stillPlace"
                    horizontalAlignment: Text.AlignRight
                    text: card.foot.place ?? ""
                }
                Aside {
                    objectName: "stillWhen"
                    horizontalAlignment: Text.AlignRight
                    text: card.foot.when ?? ""
                }
            }
            ColumnLayout {
                id: rule

                objectName: "stillScale"
                visible: card.scaleTitle !== ""
                Layout.row: line.wide ? 0 : 1
                Layout.column: line.wide ? 2 : 0
                Layout.columnSpan: line.wide ? 1 : 4
                Layout.fillWidth: !line.wide
                spacing: KanteStyle.unit(2)

                // The scale's own title follows the theme; this ground is dark in every one.
                Aside {
                    text: card.scaleTitle
                }
                KanteFalseColorScale {
                    Layout.fillWidth: true
                    orientation: Qt.Horizontal
                    labels: card.scaleLabels
                    entries: card.scaleEntries
                    Accessible.name: card.scaleTitle
                }
            }
        }
    }
}
