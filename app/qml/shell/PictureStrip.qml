import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// The pictures of a list one at a time: swiped to the next, with a line below that says which of how
// many and has a button each way (a screen reader cannot swipe). A tap asks to see it in full.
//
//   ┌───────────────────┐
//   │      picture      │ ◄─ swipe
//   ├───────────────────┤
//   │ ‹     3 / 12    › │
//   └───────────────────┘
ColumnLayout {
    id: strip

    // `{id, file, name}`, in the list's order.
    property var pictures: []
    // The one shown.
    property string current: ""
    readonly property int index: strip.pictures.findIndex(p => p.id === strip.current)
    // Height by width of the one shown; until it is read that of the one before.
    property real shape: 9 / 16

    // The person went to another one.
    signal moved(string id)
    signal opened()

    spacing: 0
    onIndexChanged: strip.show()

    // A reread gives new objects for the same pictures: the list is filled anew only when they are
    // other ones, so it does not jump.
    readonly property string key: JSON.stringify(strip.pictures.map(p => [p.id, p.file]))
    onKeyChanged: {
        list.model = strip.pictures
        strip.show()
    }

    function show() {
        if (strip.index >= 0 && strip.index !== list.currentIndex) {
            list.positionViewAtIndex(strip.index, ListView.SnapPosition)
            list.currentIndex = strip.index
        }
    }

    // Goes to the one seen, also while the list still glides: for what the page does with `current`.
    function settle() {
        strip.go(list.currentIndex)
    }

    function go(index) {
        if (index >= 0 && index < strip.pictures.length && index !== strip.index) {
            strip.moved(strip.pictures[index].id)
        }
    }

    ListView {
        id: list

        objectName: "pictureStrip"
        Layout.fillWidth: true
        Layout.preferredHeight: Math.round(width * strip.shape)
        orientation: ListView.Horizontal
        snapMode: ListView.SnapOneItem
        highlightRangeMode: ListView.StrictlyEnforceRange
        highlightMoveDuration: 0
        boundsBehavior: Flickable.StopAtBounds
        // The neighbours are read before the swipe.
        cacheBuffer: Math.max(0, width)
        clip: true
        interactive: strip.pictures.length > 1
        onMovementEnded: strip.settle()
        onWidthChanged: positionViewAtIndex(currentIndex, ListView.SnapPosition)

        delegate: Image {
            id: shot

            required property var modelData
            readonly property bool shown: modelData.id === strip.current
            readonly property real own: implicitWidth > 0 ? implicitHeight / implicitWidth : 0

            width: list.width
            height: list.height
            fillMode: Image.PreserveAspectFit
            asynchronous: true
            source: modelData.file ? "file://" + modelData.file : ""
            Accessible.role: Accessible.Graphic
            Accessible.name: modelData.name

            Binding {
                target: strip
                property: "shape"
                value: shot.own
                when: shot.shown && shot.own > 0
                restoreMode: Binding.RestoreNone
            }
            TapHandler {
                onTapped: strip.opened()
            }
        }
    }
    RowLayout {
        visible: strip.pictures.length > 1
        Layout.fillWidth: true
        spacing: 0

        component Step: CutButton {
            id: step

            property string sign: ""

            implicitWidth: KanteStyle.unit(48)
            implicitHeight: KanteStyle.unit(48)
            color: "transparent"
            opacity: step.enabled ? 1 : 0.3

            Text {
                anchors.centerIn: parent
                text: step.sign
                color: KanteStyle.textColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.8)
            }
        }

        Step {
            objectName: "picturePrevious"
            sign: "‹"
            accessibleName: Texts.t("ui.picture.previous")
            enabled: strip.index > 0
            onClicked: strip.go(strip.index - 1)
        }
        Text {
            objectName: "pictureCount"
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            text: (strip.index + 1) + " / " + strip.pictures.length
            color: KanteStyle.mutedTextColor
            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            Accessible.name: Data.fill(Texts.t("ui.picture.of"), [strip.index + 1, strip.pictures.length])
        }
        Step {
            objectName: "pictureNext"
            sign: "›"
            accessibleName: Texts.t("ui.picture.next")
            enabled: strip.index < strip.pictures.length - 1
            onClicked: strip.go(strip.index + 1)
        }
    }
}
