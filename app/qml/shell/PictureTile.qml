import QtQuick
import Kante
import Companion.Bridge

// A kept picture in a grid: the picture, cropped to the tile, and a line under it that says which.
CutButton {
    id: tile

    // Where the picture is on this device, empty or null while it is not.
    property var file: ""
    property string title: ""
    // Beside the title: the time, the focal length.
    property string meta: ""
    property color metaColor: KanteStyle.mutedTextColor

    // As most pictures are: the frame of a film.
    readonly property real shape: 16 / 9
    // Decoded as large as a tile is drawn, not as large as it was kept.
    readonly property int thumbPixels: KanteStyle.unit(260) * Screen.devicePixelRatio

    implicitHeight: shot.height + (tile.title + tile.meta !== "" ? line.height : 0)
    accessibleName: [tile.title, tile.meta].filter(t => t !== "").join(", ")

    Rectangle {
        id: shot

        width: parent.width
        height: Math.round(width / tile.shape)
        color: KanteStyle.stageColor

        Image {
            anchors.fill: parent
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            sourceSize.width: tile.thumbPixels
            source: tile.file ? "file://" + tile.file : ""
        }
        Text {
            visible: !tile.file
            anchors.fill: parent
            anchors.margins: KanteStyle.unit(8)
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            wrapMode: Text.Wrap
            text: Texts.t("ui.light.no_picture")
            color: KanteStyle.stageTextColor
            font: KanteStyle.labelFont()
        }
    }
    Item {
        id: line

        anchors.top: shot.bottom
        width: parent.width
        height: KanteStyle.unit(32)

        Text {
            id: said

            anchors.left: parent.left
            anchors.right: more.left
            anchors.margins: KanteStyle.unit(8)
            anchors.verticalCenter: parent.verticalCenter
            elide: Text.ElideRight
            text: tile.title
            color: KanteStyle.textColor
            font: KanteStyle.labelFont()
        }
        Text {
            id: more

            anchors.right: parent.right
            anchors.rightMargin: KanteStyle.unit(8)
            anchors.verticalCenter: parent.verticalCenter
            text: tile.meta
            color: tile.metaColor
            font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
        }
    }
}
