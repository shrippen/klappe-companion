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
//
// Kept by PageCache for the whole run, never made twice: Qt 6.11.3 holds a bare pointer to a
// preview that is gone and uses it as the page closes and at the next opening
// (QAndroidTextureVideoOutput::m_sink, QAndroidCameraSession::m_videoOutput). The app crashed
// now and then 1 to 2 s after a photo (QA Q4-02).
ShellPage {
    id: page

    objectName: "cameraPage"

    // The take or splat the photo belongs to.
    property string owner: ""
    property string ownerName: ""
    // The shutter was pressed and the photo is being made ready (on a thread); no second one meanwhile.
    property bool busy: false
    // The capture this page asked for, and its file once the platform has written it: only its
    // own photo closes the page (another capture may still be on its way).
    property int request: -1
    property string file: ""
    readonly property string note: Capture.error !== "" ? Texts.t(Capture.error) : ""

    folder: "vfx/"
    padding: 0
    title: page.ownerName !== "" ? Texts.t("ui.media.photo") + " · " + page.ownerName : Texts.t("ui.capture.title")

    // Opened again (PageCache): nothing of the photo before is left. Not as it closes: it is
    // still to be seen then, and the shutter would come back.
    onOpenedChanged: {
        if (!page.opened) {
            closing.start()
            return
        }
        closing.stop()
        page.busy = false
        page.request = -1
        page.file = ""
        // The viewfinder (`licht/ViewfinderPage`) may have had the camera's picture.
        if (preview.item) {
            Capture.videoSink = preview.item.videoSink
        }
    }
    // The system's back as the page's own: else Kirigami hides the page at once and shows nothing
    // until the one below has come.
    onBackRequested: event => {
        event.accepted = true
        page.leave()
    }
    Component.onDestruction: Capture.closeCamera()

    // Stopping the camera holds the app for 0.7 s (Pixel 4), so only once the page is out of
    // sight: as long as PageCache waits before it parks the page.
    Timer {
        id: closing

        interval: 600
        onTriggered: {
            Capture.closeCamera()
            preview.item?.clearOutput()
        }
    }

    // The photo is the keeper's (MediaKeeper, so back right after the shutter loses nothing); the
    // page shows "busy" until it is kept, then it closes.
    Connections {
        target: Vfx
        // A photo that arrives after the page was left closes no page.
        enabled: page.opened

        function onPhotoKept(owner, file, id) {
            if (page.file === "" || file !== page.file) {
                return
            }
            if (id === "") {
                page.busy = false
                return
            }
            // Busy until the page is gone: no second photo on the way out.
            page.leave()
        }
    }
    Connections {
        target: Capture
        enabled: page.opened

        function onPhotoTaken(file, meta, owner, request) {
            if (request === page.request) {
                page.file = file
            }
        }
        function onFailed(key) { page.busy = false }
        function onPhotoLost(owner) { page.busy = false }
    }

    Item {
        // The window between the page's head (48 units, ShellPage) and a failure's bar. Not the page's own height: that
        // follows this item (a binding loop in the scrolling frame).
        implicitHeight: page.Window.height - KanteStyle.unit(48) - (page.Window.window?.footer?.height ?? 0)

        Rectangle {
            anchors.fill: parent
            color: KanteStyle.stageColor
        }
        // The camera starts only once it has a sink to show on. Qt Multimedia's VideoOutput hangs in the
        // offscreen tests, so the test double has no preview.
        Loader {
            id: preview

            objectName: "cameraPreview"
            // Until then it would show the last picture of the photo before.
            visible: Capture.cameraReady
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
            text: page.note !== "" ? page.note : (page.busy ? Texts.t("ui.capture.saving") : Texts.t("ui.capture.starting"))
            color: KanteStyle.stageTextColor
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
                page.file = ""
                page.request = Capture.takePhoto()
            }
        }
    }
}
