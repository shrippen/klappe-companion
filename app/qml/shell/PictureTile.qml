import QtQuick
import Kante

// A kept picture in a grid: Kante's tile in the shape of a film's frame, for a file of this device.
// What nobody judges has no tier.
KanteTile {
    id: tile

    // Where the picture is on this device, empty or null while it is not.
    property var file: ""

    // Decoded as large as a tile is drawn, not as large as it was kept.
    readonly property int thumbPixels: KanteStyle.unit(260) * Screen.devicePixelRatio

    tier: KanteTile.Tier.None
    stageAspect: 16 / 9
    source: tile.file ? "file://" + tile.file : ""
    sourceSize: Qt.size(tile.thumbPixels, 0)
}
