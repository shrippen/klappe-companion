import QtQuick
import QtQuick.Layouts
import QtMultimedia
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"

// The camera (LF-79): the back camera's picture over the whole page and the shutter below it.
// The picture is kept as a photo of the take or splat `owner` and the page closes; the person
// is back where they were, with the photo in the list. Qt Multimedia's Android backend shows
// the picture (the platform's `Capture`); this page owns the VideoOutput, the platform the camera.
ShellPage {
    id: page

    objectName: "cameraPage"

    // The take or splat the photo belongs to.
    property string owner: ""
    // The shutter was pressed and the photo is being made ready; no second one meanwhile.
    property bool busy: false
    readonly property string note: Capture.error !== "" ? Texts.t(Capture.error) : ""
    readonly property string kindPhoto: "photo"
    // The page repaints "busy" before the photo (a few hundred ms of work) blocks the thread.
    readonly property int paintDelay: 60

    folder: "vfx/"
    padding: 0
    title: Texts.t("ui.capture.title")

    // The photo as the platform wrote it, with what it knows (device, position).
    function keep(file, meta) {
        page.pending = { file: file, meta: meta }
        keeper.restart()
    }
    property var pending: null

    Timer {
        id: keeper

        interval: page.paintDelay
        onTriggered: {
            const done = page.pending
            if (Vfx.preparePhoto(done.file, done.meta)
                    && Vfx.attachMedia(page.owner, page.kindPhoto, done.file) !== "") {
                page.leave()
                return
            }
            page.busy = false
        }
    }

    // Left (back button, or the photo kept): the camera is let go at once, not when the page dies.
    Connections {
        target: page.Kirigami.PageStack.pageStack

        function onPageRemoved(removed) {
            if (removed === page) {
                Capture.closeCamera()
            }
        }
    }
    Component.onDestruction: Capture.closeCamera()

    Connections {
        target: Capture

        function onPhotoTaken(file, meta) { page.keep(file, meta) }
        function onFailed(key) { page.busy = false }
    }

    Item {
        // The window below the page's head (48 units, ShellPage). Not the page's own height: that
        // follows this item (a binding loop in the scrolling frame).
        implicitHeight: page.Window.height - KanteStyle.unit(48)

        Rectangle {
            anchors.fill: parent
            color: "black"
        }
        // The camera starts only once it has a sink to show on. Qt Multimedia's VideoOutput hangs in the
        // offscreen tests, so the test double has no preview.
        Loader {
            id: preview

            anchors.fill: parent
            active: Capture.hasPreview
            onLoaded: Capture.videoSink = item.videoSink

            sourceComponent: VideoOutput {
                fillMode: VideoOutput.PreserveAspectFit
            }
        }
        Text {
            objectName: "cameraNote"
            visible: !Capture.cameraReady || page.note !== "" || page.busy
            anchors.centerIn: parent
            width: parent.width - 2 * KanteStyle.unit(24)
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            text: page.note !== "" ? page.note : Texts.t("ui.capture.starting")
            color: "white"
            font: KanteStyle.labelFont()
        }
        KanteButton {
            objectName: "shutter"
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: KanteStyle.unit(24)
            width: parent.width - 2 * KanteStyle.unit(24)
            height: KanteStyle.unit(64)
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Primary
            enabled: Capture.cameraReady && !page.busy
            text: Texts.t("ui.capture.shutter")
            onClicked: {
                page.busy = true
                Capture.takePhoto()
            }
        }
    }
}
