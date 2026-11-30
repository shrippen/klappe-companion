import QtQuick
import Kante

// Kante's dialog panel is 97 % opaque; on the phone the button behind showed through. This card
// sits under the panel in the dialog's background and is the same shape, without alpha.
//   KanteDialog { id: dialog; OpaqueBack { dialog: dialog } }
KanteCard {
    id: back

    required property var dialog
    readonly property color solid: Qt.rgba(KanteStyle.dialogColor.r, KanteStyle.dialogColor.g, KanteStyle.dialogColor.b, 1)

    parent: back.dialog.background
    anchors.fill: parent
    z: -1
    color: back.solid
    chamferBottom: KanteStyle.chamfer
}
