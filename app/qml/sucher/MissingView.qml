import QtQuick
import Kante

// What the lens would see and the phone cannot (owner, 15.12.2026): a focal length wider than the
// phone's widest. The whole view keeps its place and is hatched; the phone's picture lies smaller
// in its middle. Part of the still.
//
//   ┌──────────────────┐
//   │//////////////////│  the lens's view
//   │///┌──────────┐///│
//   │///│ picture  │///│
//   │///└──────────┘///│
//   │//////////////////│
//   └──────────────────┘
Item {
    id: missing

    // Where the picture lies in it.
    property rect seen

    // Its slanted stripes reach the corners only when it is wider by its height.
    Item {
        anchors.fill: parent
        clip: true

        KanteHazard {
            objectName: "missingStripes"
            x: -parent.height / 2
            width: parent.width + parent.height
            height: parent.height
            running: false
            stripe: KanteStyle.unit(6)
            color: Qt.alpha(KanteStyle.stageTextColor, 0.22)
            gapColor: KanteStyle.stageColor
        }
    }
    Rectangle {
        anchors.fill: parent
        color: "transparent"
        border.width: KanteStyle.borderWidth
        border.color: Qt.alpha(KanteStyle.stageTextColor, 0.6)
    }
    Rectangle {
        x: missing.seen.x - border.width
        y: missing.seen.y - border.width
        width: missing.seen.width + 2 * border.width
        height: missing.seen.height + 2 * border.width
        color: KanteStyle.stageColor
        border.width: KanteStyle.borderWidth
        border.color: KanteStyle.stageTextColor
    }
}
