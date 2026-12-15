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
    // Hands the one shown to the share dialog.
    signal shareAsked()

    // Takes no place in a layout; the viewer shows on the overlay.
    visible: false

    function open() {
        loader.active = true
        loader.item.open()
    }

    Loader {
        id: loader

        active: false

        sourceComponent: QQC2.Popup {
            id: viewer

            property bool bare: false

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
                list.model = root.pictures
                list.currentIndex = Math.max(0, root.pictures.findIndex(p => p.id === root.current))
                list.positionViewAtIndex(list.currentIndex, ListView.SnapPosition)
                Platform.setTurning(Platform.Turning.Free)
            }
            onClosed: {
                Platform.setTurning(Platform.Turning.Upright)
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
                    onMovementEnded: root.moved(model[currentIndex].id)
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
                    visible: !viewer.bare && Platform.canShare
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.rightMargin: KanteStyle.unit(12) + (room.bars?.right ?? 0)
                    anchors.topMargin: KanteStyle.unit(12) + (room.bars?.top ?? 0)
                    minHeight: KanteStyle.unit(48)
                    text: Texts.t("ui.share")
                    onClicked: root.shareAsked()
                }
            }
        }
    }
}
