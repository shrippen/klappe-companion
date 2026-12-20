import QtQuick
import Kante

// A tap target on a cut Kante surface: what the set screens are made of (tiles, toggles, tabs,
// chips). `edge` is a bar along the left side, `mark` a small sign at the top right; both say
// what colour alone must not (changed, missing).
Item {
    id: button

    property color color: KanteStyle.cardColor
    property color edge: "transparent"
    property string mark: ""
    property color markColor: KanteStyle.focusColor
    // Its distance from the right side: past a button that stands there.
    property real markMargin: KanteStyle.unit(14)
    property bool tappable: true
    property string accessibleName: ""
    // The tile is kept and edited: the children are the content.
    default property alias content: inner.data
    readonly property bool pressed: tap.pressed

    signal clicked()

    implicitHeight: KanteStyle.unit(48)
    implicitWidth: KanteStyle.unit(96)
    Accessible.role: Accessible.Button
    Accessible.name: accessibleName
    Accessible.onPressAction: button.clicked()

    KanteCard {
        anchors.fill: parent
        color: button.pressed ? KanteStyle.tint2Color : button.color
        chamfer: KanteStyle.chamferSmall
    }
    Rectangle {
        width: KanteStyle.edgeWidth
        height: parent.height
        color: button.edge
    }
    Item {
        id: inner

        anchors.fill: parent
    }
    Text {
        visible: button.mark !== ""
        anchors.top: parent.top
        anchors.right: parent.right
        anchors.topMargin: KanteStyle.unit(2)
        anchors.rightMargin: button.markMargin
        text: button.mark
        color: button.markColor
        font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, true)
    }
    TapHandler {
        id: tap

        enabled: button.tappable
        gesturePolicy: TapHandler.ReleaseWithinBounds
        // Taking the focus ends typing elsewhere, so the keyboard goes (KeyboardSpace); taken
        // before the tap is reported, so a field the tap opens keeps it (QA Q2).
        onTapped: {
            button.forceActiveFocus()
            button.clicked()
        }
    }
}
