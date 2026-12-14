import QtQuick
import QtQuick.Layouts
import QtMultimedia
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data
import "stops.js" as Stops

// The meter: the wall in the camera's picture in false colour, the numbers and what is wrong
// beside it. The platform's camera holds its exposure and sends a frame five times a second; the
// session measures it.
//
//   ┌───────────────────────┬──────┬───────────┐   The phone lies on its left side, as the sensor
//   │ picture, false colour │scale │ numbers   │   does: the content is turned with the device,
//   │ or the waveform       │      │ notes     │   whatever the window does.
//   │                       │      │ buttons   │
//   └───────────────────────┴──────┴───────────┘
ShellPage {
    id: page

    objectName: "measurePage"

    enum View { Color, Wave, Picture }

    readonly property int keptMs: 2000
    // So often a failed check of the camera is repeated before it is told.
    readonly property int triesMax: 2

    property int shown: MeasurePage.View.Color
    // The grey card is being measured: a frame to fill, no colours.
    property bool carding: false
    // The last frame, as the bridge takes it, and what it measured (`Light.measure`), null for none.
    property string frame: ""
    property var view: null
    // What the check of the exposure says about the camera (`Light.response`).
    property string cameraNote: ""
    property int tries: 0
    // The camera is this page's, opened by the tap that opened the page.
    property bool holding: true
    // What a command answered, for a moment or until the next.
    property string answer: ""
    property bool answerBad: false

    readonly property string note: {
        if (FixedCamera.error !== "") {
            return Texts.t(FixedCamera.error)
        }
        if (!FixedCamera.locked) {
            return Texts.t("ui.light.locking")
        }
        return !page.carding && page.frame !== "" && page.view === null ? Texts.t("ui.light.no_light") : ""
    }
    // Content that stands still on the device: 90° in a portrait window, 180° in a landscape one
    // turned the other way.
    readonly property bool upright: page.Window.height > page.Window.width
    readonly property int turn: upright ? 90 : (Screen.orientation === Qt.InvertedLandscapeOrientation ? 180 : 0)

    folder: "licht/"
    title: Texts.t("ui.light.measure")
    header: null
    padding: 0

    // Once: the page is destroyed after it was left, and by then the camera may be another's.
    function letGo() {
        if (page.holding) {
            page.holding = false
            FixedCamera.close()
        }
    }

    function tell(text, bad) {
        page.answer = text
        page.answerBad = bad
        if (!bad) {
            fade.restart()
        }
    }

    function takeCard() {
        if (Light.takeCard(page.frame)) {
            page.carding = false
            page.tell("✓ " + Texts.t("ui.light.card_done"), false)
        }
    }

    function keep() {
        if (Light.keep(FixedCamera.takePicture()) !== "") {
            page.tell("✓ " + Texts.t("ui.light.kept_now"), false)
        }
    }

    // Whether the camera can be measured with. Light or phone that moved meanwhile spoil the answer,
    // also to a curve: so it is asked again before the person is. Not in the dark: that stays.
    function check(full, half) {
        const note = Data.parse(Light.response(full, half))?.note ?? ""
        if (note === "") {
            page.tries = 0
        } else if (page.tries < page.triesMax && Data.parse(Light.measure(full)) !== null) {
            ++page.tries
            // Later: the camera is still telling.
            Qt.callLater(() => {
                if (page.holding) {
                    page.relock()
                }
            })
            return
        }
        page.cameraNote = note
    }

    function relock() {
        page.answer = ""
        page.cameraNote = ""
        page.view = null
        page.frame = ""
        FixedCamera.relock()
    }

    Timer {
        id: fade

        interval: page.keptMs
        onTriggered: page.answer = ""
    }
    Connections {
        target: page.Kirigami.PageStack.pageStack

        function onPageRemoved(removed) {
            if (removed === page) {
                page.letGo()
            }
        }
    }
    Component.onDestruction: page.letGo()

    Connections {
        target: FixedCamera

        function onResponse(full, half) {
            page.check(full, half)
        }
        function onFrame(json) {
            page.frame = json
            if (!page.carding) {
                page.view = Data.parse(Light.measure(json))
            }
        }
    }
    Connections {
        target: Light

        // Told here, upright for the person; the window's bar would lie on its side.
        function onFailed(key) {
            page.tell("! " + Texts.t(key), true)
            Qt.callLater(() => page.Window.window.errorSeen = true)
        }
    }

    Item {
        implicitHeight: page.Window.height

        Rectangle {
            anchors.fill: parent
            color: KanteStyle.backgroundColor
        }
        RowLayout {
            objectName: "meter"
            anchors.centerIn: parent
            width: page.upright ? parent.height : parent.width
            height: page.upright ? parent.width : parent.height
            rotation: page.turn
            spacing: 0

            Rectangle {
                id: stage

                // All the height, but the panel keeps its room.
                readonly property real pictureWidth: Math.min(parent.width - panel.minimum - scale.implicitWidth - 3 * KanteStyle.unit(10), parent.height * Stops.RATIO)

                Layout.fillHeight: true
                Layout.preferredWidth: pictureWidth
                color: KanteStyle.stageColor

                Item {
                    anchors.centerIn: parent
                    width: stage.pictureWidth
                    height: width / Stops.RATIO

                    // Qt Multimedia's VideoOutput hangs in the offscreen tests: no preview there.
                    Loader {
                        anchors.fill: parent
                        active: FixedCamera.hasPreview
                        visible: wave.visible === false
                        onLoaded: FixedCamera.videoSink = item.videoSink

                        sourceComponent: VideoOutput { fillMode: VideoOutput.Stretch }
                    }
                    WallColor {
                        objectName: "wallColor"
                        anchors.fill: parent
                        visible: !page.carding && page.view !== null && page.shown === MeasurePage.View.Color
                        values: page.view?.stops ?? []
                        columns: page.view?.columns ?? Stops.COLUMNS
                        tolerance: page.view?.tolerance ?? 0
                    }
                    KanteWaveform {
                        id: wave

                        objectName: "wallWave"
                        anchors.fill: parent
                        visible: !page.carding && page.view !== null && page.shown === MeasurePage.View.Wave
                        model: visible ? page.view.profile : []
                        bandFrom: -(page.view?.tolerance ?? 0)
                        bandTo: page.view?.tolerance ?? 0
                        yTitle: Texts.t("ui.light.wave_y")
                        xTitle: Texts.t("ui.light.wave_x")
                    }
                    // The middle third each way: what the session takes as the card.
                    Rectangle {
                        objectName: "cardFrame"
                        visible: page.carding
                        anchors.centerIn: parent
                        width: parent.width / 3
                        height: parent.height / 3
                        color: "transparent"
                        border.width: KanteStyle.unit(3)
                        border.color: KanteStyle.accentColor
                    }
                }
                Rectangle {
                    visible: page.note !== ""
                    anchors.centerIn: parent
                    width: noteText.width + 2 * KanteStyle.unit(16)
                    height: noteText.height + 2 * KanteStyle.unit(12)
                    color: KanteStyle.stageColor

                    Text {
                        id: noteText

                        objectName: "meterNote"
                        anchors.centerIn: parent
                        width: Math.min(implicitWidth, stage.width - 4 * KanteStyle.unit(16))
                        horizontalAlignment: Text.AlignHCenter
                        wrapMode: Text.Wrap
                        text: page.note
                        color: KanteStyle.stageTextColor
                        font: KanteStyle.defaultFont
                    }
                }
            }

            KanteFalseColorScale {
                id: scale

                Layout.leftMargin: KanteStyle.unit(10)
                Layout.alignment: Qt.AlignVCenter
                labels: Stops.SCALE
                title: Texts.t("ui.light.stops")
            }

            ColumnLayout {
                id: panel

                readonly property real minimum: KanteStyle.unit(250)

                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.leftMargin: KanteStyle.unit(10)
                Layout.rightMargin: KanteStyle.unit(10)
                Layout.bottomMargin: KanteStyle.unit(10)
                spacing: KanteStyle.unit(8)

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    CutButton {
                        implicitWidth: KanteStyle.unit(48)
                        color: "transparent"
                        accessibleName: Texts.t("ui.back")
                        onClicked: page.Kirigami.PageStack.pop()

                        Text {
                            anchors.centerIn: parent
                            text: "‹"
                            color: KanteStyle.textColor
                            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.8)
                        }
                    }
                    KanteSegmented {
                        objectName: "meterViews"
                        Layout.fillWidth: true
                        Layout.preferredHeight: KanteStyle.unit(48)
                        visible: !page.carding
                        model: [Texts.t("ui.light.view.color"), Texts.t("ui.light.view.wave"), Texts.t("ui.light.view.picture")]
                        currentIndex: page.shown
                        onActivated: index => page.shown = index
                    }
                    KanteSectionLabel {
                        Layout.fillWidth: true
                        visible: page.carding
                        text: Texts.t("ui.light.card")
                    }
                }
                Text {
                    visible: page.carding
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    text: Texts.t("ui.light.card_hint")
                    color: KanteStyle.textColor
                    font: KanteStyle.defaultFont
                }
                // Made with the first measurement.
                Loader {
                    Layout.fillWidth: true
                    active: page.view !== null
                    visible: active && !page.carding

                    sourceComponent: WallValues { view: page.view }
                }
                // The worst first; what does not fit scrolls.
                Flickable {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    contentHeight: notes.implicitHeight
                    clip: true

                    Column {
                        id: notes

                        width: parent.width
                        spacing: KanteStyle.unit(4)

                        Text {
                            objectName: "meterAnswer"
                            visible: page.answer !== ""
                            width: parent.width
                            wrapMode: Text.Wrap
                            text: page.answer
                            color: page.answerBad ? KanteStyle.warningColor : KanteStyle.positiveTextColor
                            font: KanteStyle.defaultFont
                        }
                        Repeater {
                            model: [page.cameraNote].concat(page.carding ? [] : (page.view?.notes ?? [])).filter(n => n !== "")

                            Text {
                                required property string modelData

                                objectName: "wallNote"
                                width: notes.width
                                wrapMode: Text.Wrap
                                text: "! " + modelData
                                color: KanteStyle.textColor
                                font: KanteStyle.defaultFont
                            }
                        }
                    }
                }
                KanteButton {
                    objectName: "cardButton"
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(48)
                    text: page.carding ? Texts.t("ui.cancel") : Texts.t("ui.light.card")
                    onClicked: {
                        page.answer = ""
                        page.carding = !page.carding
                    }
                }
                KanteButton {
                    objectName: "relockButton"
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(48)
                    // Also after a failure: it opens a camera that was lost.
                    enabled: FixedCamera.locked || FixedCamera.error !== ""
                    text: Texts.t("ui.light.relock")
                    onClicked: {
                        page.tries = 0
                        page.relock()
                    }
                }
                KanteButton {
                    objectName: "keepButton"
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(56)
                    size: KanteButton.Size.Large
                    emphasis: KanteButton.Emphasis.Primary
                    enabled: FixedCamera.locked && (page.carding ? page.frame !== "" : page.view !== null)
                    text: page.carding ? Texts.t("ui.light.card_take") : Texts.t("ui.light.keep")
                    onClicked: page.carding ? page.takeCard() : page.keep()
                }
            }
        }
    }
}
