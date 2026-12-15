import QtQuick
import Kante

// One picture in the full view: two fingers (or the wheel) zoom about where they are, one moves it
// while it is zoomed, a double tap zooms in and out. Never smaller than the window, and never moved
// off it.
Item {
    id: view

    property string file: ""
    readonly property real largest: 8
    readonly property real tapZoom: 3
    // 1: the whole picture shows.
    property real zoom: 1
    readonly property bool zoomed: view.zoom > 1.01

    signal tapped()

    clip: true
    onWidthChanged: view.reset()
    onHeightChanged: view.reset()

    function reset() {
        view.zoom = 1
        picture.x = 0
        picture.y = 0
    }

    // Keeps the point of the picture under `at` (of the window) where it is.
    function zoomTo(next, at) {
        const zoom = Math.max(1, Math.min(view.largest, next))
        const by = zoom / view.zoom
        view.zoom = zoom
        view.place(at.x - (at.x - picture.x) * by, at.y - (at.y - picture.y) * by)
    }

    // Along a side where the picture is smaller than the window it stays in the middle.
    function place(x, y) {
        picture.x = view.held(x, view.width, picture.paintedWidth * view.zoom)
        picture.y = view.held(y, view.height, picture.paintedHeight * view.zoom)
    }

    function held(at, window, drawn) {
        const middle = window * (1 - view.zoom) / 2
        const room = Math.max(0, (drawn - window) / 2)
        return Math.max(middle - room, Math.min(middle + room, at))
    }

    Image {
        id: picture

        objectName: "zoomPicture"
        width: view.width
        height: view.height
        transformOrigin: Item.TopLeft
        scale: view.zoom
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        source: view.file !== "" ? "file://" + view.file : ""
    }

    PinchHandler {
        id: pinch

        property real before: 1
        property point last: Qt.point(0, 0)

        objectName: "zoomPinch"
        target: null
        onActiveChanged: {
            if (active) {
                before = view.zoom
                last = centroid.position
            }
        }
        onActiveScaleChanged: view.zoomTo(before * activeScale, centroid.position)
        onCentroidChanged: {
            if (active) {
                view.place(picture.x + centroid.position.x - last.x, picture.y + centroid.position.y - last.y)
                last = centroid.position
            }
        }
    }
    DragHandler {
        property point last: Qt.point(0, 0)

        objectName: "zoomDrag"
        target: null
        enabled: view.zoomed
        onActiveChanged: last = Qt.point(0, 0)
        onActiveTranslationChanged: {
            view.place(picture.x + activeTranslation.x - last.x, picture.y + activeTranslation.y - last.y)
            last = Qt.point(activeTranslation.x, activeTranslation.y)
        }
    }
    WheelHandler {
        onWheel: event => view.zoomTo(view.zoom * Math.pow(1.2, event.angleDelta.y / 120), Qt.point(event.x, event.y))
    }
    TapHandler {
        // A second tap that follows a first takes the first one back: the buttons show as before.
        onTapped: point => {
            view.tapped()
            if (tapCount !== 2) {
                return
            }
            if (view.zoomed) {
                view.reset()
                return
            }
            view.zoomTo(view.tapZoom, point.position)
        }
    }
}
