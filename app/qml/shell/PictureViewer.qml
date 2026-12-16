import QtQuick
import QtQuick.Controls as QQC2
import Kante
import Companion.Bridge
import Companion.Platform

// The pictures of a list over the whole window, one at a time (owner, 15.12.2026): swiped to the
// next while the whole picture shows, zoomed and moved with the fingers (`ZoomPicture`). The phone
// may be turned meanwhile. A tap hides and shows the buttons. Made at its first `open()` (NF-08).
Item {
    id: root

    // `{id, file, name}`, in the list's order.
    property var pictures: []
    property string current: ""

    // The person went to another one.
    signal moved(string id)
    // Hands on the one shown, `current` by then.
    signal shareAsked()
    // What became of it: the page says it under the viewer, where nobody reads it.
    property string note: ""

    // Takes no place in a layout; the viewer shows on the overlay.
    visible: false

    function open() {
        loader.active = true
        loader.item.open()
    }

    function close() {
        loader.item?.close()
    }

    Loader {
        id: loader

        active: false

        sourceComponent: QQC2.Popup {
            id: viewer

            property bool bare: false
            // The note is of the picture shown.
            property bool noted: false
            // What the list shows; empty while it is closed.
            property var shown: []

            // Also while the list still glides: the person sees this one already.
            function settle() {
                const seen = viewer.shown[list.currentIndex]?.id ?? root.current
                if (seen !== root.current) {
                    root.moved(seen)
                }
            }

            objectName: "pictureViewer"
            parent: QQC2.Overlay.overlay
            width: parent ? parent.width : 0
            height: parent ? parent.height : 0
            modal: true
            focus: true
            padding: 0
            margins: 0
            // Also the system's back on Android.
            closePolicy: QQC2.Popup.CloseOnEscape
            enter: null
            exit: null
            background: Rectangle { color: KanteStyle.stageColor }

            onAboutToShow: {
                viewer.bare = false
                viewer.noted = false
                viewer.shown = root.pictures
                list.model = viewer.shown
                list.currentIndex = Math.max(0, root.pictures.findIndex(p => p.id === root.current))
                list.positionViewAtIndex(list.currentIndex, ListView.SnapPosition)
                Platform.setTurning(Platform.Turning.Free)
            }
            onClosed: {
                Platform.setTurning(Platform.Turning.Upright)
                // Still gliding: it ends here, at the one seen. Emptied while it moves, the list
                // would ask for its place in the middle of the change.
                list.cancelFlick()
                viewer.settle()
                viewer.shown = []
                // Their pictures are large.
                list.model = []
            }

            contentItem: Item {
                id: room

                // The picture may lie under the system's bars, the buttons may not.
                readonly property var bars: viewer.parent?.SafeArea.margins

                ListView {
                    id: list

                    objectName: "viewerList"
                    anchors.fill: parent
                    orientation: ListView.Horizontal
                    snapMode: ListView.SnapOneItem
                    highlightRangeMode: ListView.StrictlyEnforceRange
                    highlightMoveDuration: 0
                    boundsBehavior: Flickable.StopAtBounds
                    cacheBuffer: Math.max(0, width)
                    interactive: !(currentItem?.zoomed ?? false)
                    focus: true
                    onCurrentIndexChanged: viewer.noted = false
                    onMovementEnded: viewer.settle()
                    onWidthChanged: positionViewAtIndex(currentIndex, ListView.SnapPosition)

                    delegate: ZoomPicture {
                        required property var modelData

                        width: list.width
                        height: list.height
                        file: modelData.file ?? ""
                        Accessible.role: Accessible.Graphic
                        Accessible.name: modelData.name
                        // The next one is seen whole, and so is this one when it comes back.
                        ListView.onIsCurrentItemChanged: reset()
                        onTapped: viewer.bare = !viewer.bare
                    }
                }
                KanteOverlayButton {
                    objectName: "viewerClose"
                    visible: !viewer.bare
                    anchors.left: parent.left
                    anchors.top: parent.top
                    anchors.leftMargin: KanteStyle.unit(12) + (room.bars?.left ?? 0)
                    anchors.topMargin: KanteStyle.unit(12) + (room.bars?.top ?? 0)
                    minHeight: KanteStyle.unit(48)
                    text: "×"
                    Accessible.name: Texts.t("ui.back")
                    onClicked: viewer.close()
                }
                KanteOverlayButton {
                    objectName: "viewerShare"
                    visible: !viewer.bare
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.rightMargin: KanteStyle.unit(12) + (room.bars?.right ?? 0)
                    anchors.topMargin: KanteStyle.unit(12) + (room.bars?.top ?? 0)
                    minHeight: KanteStyle.unit(48)
                    text: Texts.t(Platform.canShare ? "ui.share" : "ui.save.folder")
                    onClicked: {
                        viewer.settle()
                        viewer.noted = true
                        root.shareAsked()
                    }
                }
                Rectangle {
                    visible: note.visible
                    anchors.fill: note
                    anchors.margins: -KanteStyle.unit(12)
                    color: Qt.alpha(KanteStyle.stageColor, 0.75)
                }
                Text {
                    id: note

                    objectName: "viewerNote"
                    visible: viewer.noted && root.note !== ""
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: KanteStyle.unit(32) + (room.bars?.bottom ?? 0)
                    width: Math.min(implicitWidth, parent.width - KanteStyle.unit(48))
                    wrapMode: Text.Wrap
                    text: root.note
                    color: KanteStyle.stageTextColor
                    font: KanteStyle.defaultFont
                }
            }
        }
    }
}
