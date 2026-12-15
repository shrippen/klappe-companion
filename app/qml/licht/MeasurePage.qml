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
import "views.js" as Views

// The meter: the camera's picture in its analysis views (false colour, picture with frame lines,
// waveform), the numbers and what is wrong beside them. The platform's camera holds its exposure and
// sends a frame five times a second; the session measures it. The window turns with the phone here.
//
//   on its side: all views, one tapped (or       upright: swipe the picture's views above,
//   pinched open) fills the screen                the waveform's below
//   ┌───────┬───────┬───────┐  ┌───────────────┐  ┌─────────────┐
//   │colour │picture│‹      │  │ ▣ ⋯     [Alle]│  │ ‹ Wand      │
//   ├───────┴───────┤numbers│  │   one view    │  │ colour ◂ ▸  │
//   │ wave          │buttons│  │ ▣             │  │ wave        │
//   │               │       │  │      [Festh.] │  │ numbers     │
//   └───────────────┴───────┘  └───────────────┘  │ buttons     │
//                                                 └─────────────┘
ShellPage {
    id: page

    objectName: "measurePage"

    // The whole window, also where pages stand side by side (`Main.qml`).
    readonly property bool alone: true
    // The issue form for a colour chart (`.github/ISSUE_TEMPLATE/farbtafel.yml`).
    // How a link opens: the browser (a test puts its own).
    property var openLink: url => Qt.openUrlExternally(url)
    readonly property string chartForm: "https://github.com/shrippen/klappe-companion/issues/new?template=farbtafel.yml"
    readonly property int keptMs: 2000
    // So often a failed check of the camera is repeated before it is told.
    readonly property int triesMax: 2
    // A pinch that grows or shrinks the view by this much opens or closes it.
    readonly property real pinchStep: 1.25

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
    // How the views look (`Light.look`): kept on the phone.
    property var look: Data.parse(Light.look()) ?? ({})
    // The bands of the chosen maker's scale (`Light.bands`), [] for the wall's own.
    property var bands: Data.parse(Light.bands()) ?? []
    // The picture view's colour chain (`Light.chain`), null while no LUT is shown.
    property var chain: Data.parse(Light.chain()) ?? null
    // The views on the screen: the camera draws traces only for these.
    readonly property var shown: {
        if (!page.lying) {
            return [page.look.top_view ?? "false_color", page.look.bottom_view ?? "wave"]
        }
        const focus = page.look.focus ?? null
        return focus === null ? Views.ALL.map(v => v.id) : [focus]
    }
    readonly property var traces: {
        const look = page.look
        const wave = page.shown.includes("wave") && (look.wave_mode ?? "wall") !== "wall"
        return {
            wave: wave ? look.wave_mode : "",
            scope: page.shown.includes("scope"),
            gain: (look.scope_gain ?? false) ? 2 : 1,
            bright: look.scope_bright ?? false,
            turn: page.turn,
            colors: { luma: KanteStyle.stageTextColor, red: KanteStyle.scopeColor("R"), green: KanteStyle.scopeColor("G"), blue: KanteStyle.scopeColor("B") }
        }
    }

    readonly property string note: {
        if (FixedCamera.error !== "") {
            return Texts.t(FixedCamera.error)
        }
        if (!FixedCamera.locked) {
            return Texts.t("ui.light.locking")
        }
        return !page.carding && page.frame !== "" && page.view === null ? Texts.t("ui.light.no_light") : ""
    }
    readonly property bool lying: page.Window.width > page.Window.height
    // How far the sensor's picture is turned for the person: the sensor lies as the phone does on
    // its left side.
    readonly property int turn: {
        const o = Screen.orientation
        if (page.lying) {
            return o === Qt.InvertedLandscapeOrientation ? 180 : 0
        }
        return o === Qt.InvertedPortraitOrientation ? 270 : 90
    }

    folder: "licht/"
    title: Texts.t("ui.light.measure")
    header: null
    padding: 0

    Component.onCompleted: Platform.setTurning(Platform.Turning.Free)
    onTracesChanged: FixedCamera.setTraces(page.traces)

    // Once: the page is destroyed after it was left, and by then the camera may be another's.
    function letGo() {
        if (page.holding) {
            page.holding = false
            FixedCamera.close()
            Platform.setTurning(Platform.Turning.Upright)
        }
    }

    // One setting of the views changed: saved at once, shown if the session took it.
    function change(key, value) {
        const next = Object.assign({}, page.look)
        next[key] = value
        if (Light.setLook(JSON.stringify(next))) {
            page.look = next
            page.bands = Data.parse(Light.bands()) ?? []
            page.chain = Data.parse(Light.chain()) ?? null
        }
    }

    // "⋯" of a view: the frame, the maker's scale of the false colour, the waveform's mode.
    function openMenu(viewId, at) {
        if (viewId === "picture") {
            frameMenu.show(at)
            return
        }
        const wave = viewId === "wave"
        const key = wave ? "wave_mode" : "false_template"
        const values = wave ? Views.WAVE_MODES : Views.TEMPLATES
        const prefix = wave ? "ui.light.wave_mode." : "ui.light.template."
        choiceMenu.active = true
        const menu = choiceMenu.item
        menu.title = Texts.t(wave ? "ui.light.view.wave" : "ui.light.view.color")
        menu.choices = values.map(v => ({ value: v, text: Texts.t(prefix + v) }))
        menu.current = page.look[key] ?? values[0]
        menu.key = key
        menu.openAt(at)
    }

    function tell(text, bad) {
        page.answer = text
        page.answerBad = bad
        if (!bad) {
            fade.restart()
        }
    }

    function card() {
        page.answer = ""
        page.carding = !page.carding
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

    // The chart's photo goes to the share sheet (no location in it), then the form opens in the
    // browser with the phone's model; the person attaches the photo there.
    function sendChart() {
        const picture = FixedCamera.takePicture()
        if (picture === "") {
            return
        }
        Platform.share(picture, "image/jpeg")
        const model = Platform.deviceModel()
        page.openLink(page.chartForm + "&title=" + encodeURIComponent("Farbtafel: " + model)
            + "&model=" + encodeURIComponent(model))
    }

    function restart() {
        page.tries = 0
        page.relock()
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

        // The one live picture: every view shows it through its own ShaderEffectSource. Qt
        // Multimedia's VideoOutput hangs in the offscreen tests: no preview there.
        Loader {
            id: preview

            // As large as it gets on the screen: a pixel of the camera for each of the screen's.
            height: Math.min(page.Window.width, page.Window.height)
            width: height * Stops.RATIO
            active: FixedCamera.hasPreview
            onLoaded: FixedCamera.videoSink = item.videoSink

            sourceComponent: VideoOutput { fillMode: VideoOutput.Stretch }
        }
        // Over the preview, which only the views show.
        Rectangle {
            anchors.fill: parent
            color: KanteStyle.backgroundColor
        }
        Loader {
            objectName: page.lying ? "lyingMeter" : "uprightMeter"
            anchors.fill: parent
            sourceComponent: page.lying ? (page.look.focus ?? "") === "" ? grid : focused : upright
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
                width: Math.min(implicitWidth, page.width - 4 * KanteStyle.unit(16))
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: page.note
                color: KanteStyle.stageTextColor
                font: KanteStyle.defaultFont
            }
        }
    }

    // A view of the meter's state.
    component View: AnalysisView {
        look: page.look
        view: page.view
        video: preview.item
        turn: page.turn
        carding: page.carding
        bands: page.bands
        chain: page.chain
        traces: FixedCamera.traceNumber
        name: Texts.t(Views.named(viewId).key)
    }

    // The back button, on the views' ground or the page's.
    component Back: CutButton {
        implicitWidth: KanteStyle.unit(48)
        implicitHeight: KanteStyle.unit(48)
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

    // One of the areas of the upright phone: its views side by side, swiped one at a time, and
    // below them a bar with their switches and the dots (on the views they hid the waveform's axes).
    //
    //   ┌──────────────────┐
    //   │  view ◂ ▸        │
    //   ├──────────────────┤
    //   │ [switch][⋯]  ■ ▪ │
    //   └──────────────────┘
    component Swiped: Item {
        id: area

        required property bool image
        readonly property var views: Views.area(area.image)
        readonly property string lookKey: area.image ? "top_view" : "bottom_view"
        readonly property int current: Math.max(0, area.views.findIndex(v => v.id === page.look[area.lookKey]))

        ListView {
            id: strip

            objectName: area.image ? "topStrip" : "bottomStrip"
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            // Never below zero: a ListView of negative height makes every view at once.
            height: Math.max(0, area.height - bar.height)
            orientation: ListView.Horizontal
            snapMode: ListView.SnapOneItem
            highlightRangeMode: ListView.StrictlyEnforceRange
            boundsBehavior: Flickable.StopAtBounds
            interactive: area.views.length > 1
            // Only the view shown is made: the next one comes with the swipe.
            cacheBuffer: 0
            clip: true
            model: area.views
            currentIndex: area.current
            onMovementEnded: page.change(area.lookKey, area.views[strip.currentIndex].id)

            delegate: View {
                required property var modelData

                width: strip.width
                height: strip.height
                viewId: modelData.id
            }
        }
        Item {
            id: bar

            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            height: KanteStyle.unit(48) + KanteStyle.unit(8)
        }
        ViewTools {
            anchors.left: bar.left
            anchors.verticalCenter: bar.verticalCenter
            anchors.leftMargin: KanteStyle.unit(8)
            rows: 1
            viewId: area.views[area.current].id
            look: page.look
            onSwitched: (key, value) => page.change(key, value)
            onMenu: (viewId, at) => page.openMenu(viewId, at)
        }
        // Only where there is something to swipe to.
        Loader {
            anchors.right: bar.right
            anchors.verticalCenter: bar.verticalCenter
            active: area.views.length > 1

            sourceComponent: KantePageDots {
                objectName: area.image ? "topDots" : "bottomDots"
                // NF-04: 48 dp.
                touchSize: Math.max(48, KanteStyle.unit(48))
                count: area.views.length
                currentIndex: area.current
                names: area.views.map(v => Texts.t(v.key))
                onActivated: index => page.change(area.lookKey, area.views[index].id)
            }
        }
    }

    Component {
        id: upright

        ColumnLayout {
            spacing: KanteStyle.unit(6)

            RowLayout {
                Layout.fillWidth: true
                spacing: 0

                Back {}
                KanteSectionLabel {
                    Layout.fillWidth: true
                    text: page.carding ? Texts.t("ui.light.card") : page.title
                }
            }
            Swiped {
                objectName: "topArea"
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.preferredHeight: 3
                image: true
            }
            Swiped {
                objectName: "bottomArea"
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.preferredHeight: 2
                image: false
            }
            MeasurePanel {
                Layout.fillWidth: true
                Layout.leftMargin: KanteStyle.unit(10)
                Layout.rightMargin: KanteStyle.unit(10)
                Layout.bottomMargin: KanteStyle.unit(10)
                Layout.maximumHeight: implicitHeight
                meter: page
            }
        }
    }

    // On its side, all views and the panel beside them; a tap or a pinch opens one. The waveform
    // lies under the two pictures, as wide as both.
    Component {
        id: grid

        RowLayout {
            spacing: KanteStyle.unit(2)

            GridLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                columns: 3
                rowSpacing: KanteStyle.unit(2)
                columnSpacing: KanteStyle.unit(2)

                Repeater {
                    model: Views.ALL

                    View {
                        id: tile

                        required property var modelData

                        objectName: "tile"
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        // The waveform as wide as two pictures, the vectorscope beside it.
                        Layout.columnSpan: tile.viewId === "wave" ? 2 : 1
                        Layout.preferredWidth: 1
                        Layout.preferredHeight: 1
                        viewId: modelData.id
                        named: true

                        TapHandler {
                            onTapped: page.change("focus", tile.viewId)
                        }
                        PinchHandler {
                            target: null
                            onActiveChanged: {
                                if (!active && activeScale > page.pinchStep) {
                                    page.change("focus", tile.viewId)
                                }
                            }
                        }
                    }
                }
            }
            ColumnLayout {
                Layout.preferredWidth: KanteStyle.unit(350)
                Layout.maximumWidth: KanteStyle.unit(350)
                Layout.fillHeight: true
                spacing: 0

                Back {}
                MeasurePanel {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.leftMargin: KanteStyle.unit(10)
                    Layout.rightMargin: KanteStyle.unit(10)
                    Layout.bottomMargin: KanteStyle.unit(10)
                    meter: page
                }
            }
        }
    }

    // On its side, one view as large as the screen; its switches float on it (owner, 14.12.2026).
    Component {
        id: focused

        View {
            id: big

            objectName: "focusedView"
            viewId: page.look.focus
            inset: tools.width + KanteStyle.unit(16)

            PinchHandler {
                target: null
                onActiveChanged: {
                    if (!active && activeScale < 1 / page.pinchStep) {
                        page.change("focus", null)
                    }
                }
            }
            ViewTools {
                id: tools

                anchors.left: parent.left
                anchors.verticalCenter: parent.verticalCenter
                anchors.margins: KanteStyle.unit(8)
                columns: 1
                viewId: big.viewId
                look: page.look
                onSwitched: (key, value) => page.change(key, value)
                onMenu: (viewId, at) => page.openMenu(viewId, at)
            }
            KanteOverlayButton {
                objectName: "allViews"
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.margins: KanteStyle.unit(8)
                implicitHeight: KanteStyle.unit(48)
                text: Texts.t("ui.light.all")
                onClicked: page.change("focus", null)
            }
            Text {
                visible: page.answer !== ""
                anchors.left: parent.left
                anchors.bottom: parent.bottom
                anchors.margins: KanteStyle.unit(12)
                text: page.answer
                color: page.answerBad ? KanteStyle.warningColor : KanteStyle.positiveTextColor
                font: KanteStyle.defaultFont
            }
            KanteOverlayButton {
                objectName: "focusKeep"
                implicitHeight: KanteStyle.unit(48)
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                anchors.margins: KanteStyle.unit(8)
                enabled: FixedCamera.locked && (page.carding ? page.frame !== "" : page.view !== null)
                text: page.carding ? Texts.t("ui.light.card_take") : Texts.t("ui.light.keep")
                onClicked: page.carding ? page.takeCard() : page.keep()
            }
        }
    }

    // Made at the first "⋯".
    Loader {
        id: choiceMenu

        active: false

        sourceComponent: ChoiceMenu {
            property string key: ""

            onChosen: value => page.change(key, value)
        }
    }
    Loader {
        id: frameMenu

        function show(at) {
            frameMenu.active = true
            frameMenu.item.ratio = page.look.frame_ratio ?? 0
            frameMenu.item.openAt(at)
        }

        active: false

        sourceComponent: FrameMenu {
            onChosen: r => {
                page.change("frame_ratio", r)
                page.change("frame_on", true)
                close()
            }
            onChart: page.sendChart()
        }
    }
}
