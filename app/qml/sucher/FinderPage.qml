import QtQuick
import QtMultimedia
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../licht"
import "../shell/data.js" as Data

// The Sucher (E-30), the module's first page: the back camera's picture as a lens of a focal length
// shows it on the project's camera format, with the frame lines and the look LUT of Licht
// (`Light.look`, `Light.chain`, E-29), and the shutter that keeps the frame's inside as seen with
// a line under it (`StillCard`, `Sucher.keep`). Whichever lens of the phone comes nearest is used.
// The focal length is set on the wheel of `CameraFrame`, as Licht's views are; two fingers set any
// between. What can be set is behind the gear, what was kept behind "BILDER".
//
// Kept by PageCache for the whole run, like the photo's page: the preview is handed to `Finder`
// as the page opens.
ShellPage {
    id: page

    objectName: "finderPage"

    // The whole window, also where pages stand side by side (`Main.qml`).
    readonly property bool alone: true
    // The location the stills are kept at, "" for none (`Sucher.places`).
    property string place: ""
    property string placeName: ""
    // The focal lengths offered, in mm on the project's format.
    readonly property var steps: [18, 25, 35, 50, 85, 135]
    // The step the wheel stands at: the nearest to the focal length.
    readonly property int step: page.steps.reduce((best, mm, i) => Math.abs(mm - Finder.focal) < Math.abs(page.steps[best] - Finder.focal) ? i : best, 0)
    readonly property int keptMs: 2000
    property bool hasProject: false
    property var format: ({ name: "", width_mm: 0, height_mm: 0 })
    property var formats: []
    // What the line under a still can say, `[{key, name, shown}]`.
    property var fields: []
    property var look: ({})
    // The colour chain (`Light.chain`), null while no LUT is shown.
    property var chain: null
    property string lutName: ""
    readonly property real frameRatio: (look.frame_on ?? true) ? (look.frame_ratio ?? 0) : 0
    readonly property string note: !page.hasProject ? Texts.t("ui.sucher.no_project")
        : !Finder.available ? Texts.t("ui.sucher.no_camera") : Finder.error !== "" ? Texts.t(Finder.error) : ""
    // Where the preview shows the picture whole; all of the stage without a preview (a test sets its own).
    property rect contentRect: preview.item?.contentRect ?? Qt.rect(0, 0, view.width, view.height)
    // How much it grows to fill the stage, about the middle.
    readonly property real grow: !frame.filled || contentRect.width <= 0 || contentRect.height <= 0 ? 1
        : Math.max(view.width / contentRect.width, view.height / contentRect.height)
    // Where the picture lies in the stage; filled, beyond its edges.
    readonly property rect pictureRect: Qt.rect(view.width / 2 + (contentRect.x - view.width / 2) * grow,
                                                view.height / 2 + (contentRect.y - view.height / 2) * grow,
                                                contentRect.width * grow, contentRect.height * grow)
    // What became of a still, for a moment.
    property string answer: ""
    property bool answerBad: false
    // The shutter was pressed and the still is being made; no second one meanwhile.
    property bool busy: false

    folder: "sucher/"
    title: Texts.t("ui.sucher.title")
    header: null
    padding: 0

    function read() {
        page.hasProject = Sucher.hasProject()
        page.formats = Data.parse(Sucher.formats()) ?? []
        page.fields = Data.parse(Sucher.footFields()) ?? []
        page.format = Data.parse(Sucher.format()) ?? page.format
        page.look = Data.parse(Light.look()) ?? ({})
        page.chain = (page.look.lut_on ?? false) ? (Data.parse(Light.chain()) ?? null) : null
        const luts = Data.parse(Light.luts()) ?? []
        page.lutName = page.chain ? (luts.find(l => l.id === page.look.lut)?.name ?? "") : ""
        Finder.setFormat(page.format.width_mm, page.format.height_mm)
    }

    // The camera starts with the tap that opens the page; its permission is asked then.
    onOpenedChanged: {
        if (!page.opened) {
            closing.start()
            page.place = ""
            page.placeName = ""
            Platform.setTurning(Platform.Turning.Upright)
            return
        }
        closing.stop()
        page.read()
        Platform.setTurning(Platform.Turning.Free)
        if (preview.item) {
            Finder.videoSink = preview.item.videoSink
        }
        page.answer = ""
        if (page.hasProject) {
            Finder.open()
        }
    }
    Component.onDestruction: Finder.close()

    // The system's back waits for a picture being made, as the button does.
    onBackRequested: event => {
        if (page.busy) {
            event.accepted = true
            frame.whenWritten(page.close)
        }
    }

    // Stopping the camera holds the app for a moment: once the page is out of sight.
    Timer {
        id: closing

        interval: 600
        onTriggered: Finder.close()
    }

    // A switch or the sheet behind the gear changed the look: saved at once, shown if Licht took it.
    function change(key, value) {
        const next = Object.assign({}, page.look)
        next[key] = value
        if (Light.setLook(JSON.stringify(next))) {
            page.read()
        }
    }

    function tell(text, bad) {
        page.answer = text
        page.answerBad = bad
        fade.restart()
    }

    Timer {
        id: fade

        interval: page.keptMs * (page.answerBad ? 3 : 1)
        onTriggered: page.answer = ""
    }

    function setFormat(name) {
        const f = page.formats.find(one => one.name === name)
        Sucher.setFormat(f.name, f.width_mm, f.height_mm)
        page.read()
    }

    function toggle(key) {
        const next = page.fields.filter(f => f.shown !== (f.key === key)).map(f => f.key)
        if (Sucher.setFootFields(JSON.stringify(next))) {
            page.read()
        }
    }

    // Opened from a location's page ("Ohne Drehort" too), its stills are the page below.
    function showKept() {
        if (page.placeName !== "") {
            page.close()
            return
        }
        page.swap("ListPage", {})
    }

    // What the still keeps of `view`: the frame's inside, or the whole picture.
    function crop() {
        const f = page.frameRatio > 0 ? guide.frame : Qt.rect(0, 0, picture.width, picture.height)
        return Qt.rect(picture.x + f.x, picture.y + f.y, f.width, f.height)
    }

    // What the bridge is told of the still: its focal length as the shutter is pressed.
    property real shotFocal: 0

    function shoot() {
        page.shotFocal = Finder.focal
        page.busy = true
    }

    function keep(file) {
        const id = file !== "" ? Sucher.keep(file, page.shotFocal, page.frameRatio, page.frameRatio > 0 ? 1 : 0,
                                             page.lutName, page.place, NaN, NaN) : ""
        page.tell(id !== "" ? "✓ " + Texts.t("ui.sucher.kept") : "! " + Texts.t("ui.sucher.not_kept"), id === "")
        if (id === "") {
            frame.stay()
        }
        // Last: whoever waited to leave goes now.
        page.busy = false
    }

    Rectangle {
        implicitHeight: page.Window.height
        color: KanteStyle.stageColor

        // The picture as seen (LUT included, frame lines not), cut to the frame, with its line:
        // under the page's ground while it is made.
        Loader {
            z: -1
            active: page.busy

            sourceComponent: StillCard {
                columns: 1
                foot: Data.parse(Sucher.foot(page.shotFocal, page.frameRatio, page.frameRatio > 0 ? 1 : 0,
                                             page.lutName, page.place, NaN, NaN)) ?? ({})
                // Not inside the signal: the loader must not drop the card that still speaks.
                onWritten: file => Qt.callLater(page.keep, file)

                ShaderEffectSource {
                    readonly property rect cut: page.crop()

                    objectName: "stillCut"
                    width: cut.width
                    height: cut.height
                    sourceItem: view
                    sourceRect: cut
                }
            }
        }
        CameraFrame {
            id: frame

            objectName: "cameraFrame"
            anchors.fill: parent
            names: page.steps.map(mm => Texts.number(mm))
            spoken: page.steps.map(mm => Texts.number(mm) + " mm")
            currentIndex: page.step
            filled: page.look.fill ?? false
            shutterText: Texts.t("ui.sucher.keep")
            busy: page.busy
            shutterEnabled: Finder.ready && !page.busy && page.hasProject
            onTurned: index => Finder.setFocal(page.steps[index])
            onFillAsked: filled => page.change("fill", filled)
            onSettings: sheet.open()
            onKeptAsked: page.showKept()
            onLeaveAsked: page.close()
            onShot: page.shoot()

            tools: ViewTools {
                upright: frame.lying
                room: frame.toolsRoom
                viewId: "picture"
                look: page.look
                onSwitched: (key, value) => page.change(key, value)
            }
            // On its side in the room beside the picture, which they must not cover; filled, as
            // narrow. Upright always two lines, so the picture stays still.
            status: Column {
                id: words

                readonly property real beside: picture.x - 2 * frame.gap
                readonly property real room: !frame.lying ? width : beside > KanteStyle.unit(64) ? beside : KanteStyle.unit(160)

                spacing: KanteStyle.unit(2)

                Text {
                    objectName: "finderFocal"
                    width: words.room
                    wrapMode: frame.lying ? Text.Wrap : Text.NoWrap
                    elide: frame.lying ? Text.ElideNone : Text.ElideRight
                    // In tenths, as the still's line says it: "35,4 mm · Super 35".
                    text: Texts.t("ui.sucher.focal").replace("%1", Texts.number(Math.round(Finder.focal * 10) / 10))
                                                    .replace("%2", page.format.name)
                    color: KanteStyle.stageTextColor
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
                }
                // What became of the still, else what the phone cannot reach, else where it is kept.
                Text {
                    readonly property bool out: Finder.reach !== Finder.Within
                    readonly property string reach: Texts.t(Finder.reach === Finder.TooWide ? "ui.sucher.too_wide" : "ui.sucher.too_long")

                    objectName: "finderSaid"
                    width: words.room
                    wrapMode: frame.lying ? Text.Wrap : Text.NoWrap
                    elide: frame.lying ? Text.ElideNone : Text.ElideRight
                    text: page.answer !== "" ? page.answer : out ? "! " + reach : page.place !== "" ? page.placeName : Texts.t("ui.sucher.no_place")
                    color: page.answer !== "" ? KanteStyle.readable(page.answerBad ? KanteStyle.warningColor : KanteStyle.positiveTextColor, KanteStyle.stageColor)
                        : out ? KanteStyle.readable(KanteStyle.warningColor, KanteStyle.stageColor) : KanteStyle.stageTextColor
                    font: KanteStyle.defaultFont
                }
            }

            // The preview and the LUT on it, nothing over them: what the shutter grabs.
            Item {
                id: view

                anchors.fill: parent

                // Filled, it grows beyond the stage as a whole: cropped by VideoOutput itself, the
                // still would have nothing beyond the stage's edge.
                Item {
                    id: film

                    anchors.fill: parent

                    // Qt Multimedia's VideoOutput hangs in the offscreen tests: the test double has no preview.
                    Loader {
                        id: preview

                        objectName: "finderPreview"
                        anchors.fill: parent
                        scale: page.grow
                        visible: Finder.ready
                        active: Finder.hasPreview

                        sourceComponent: VideoOutput { fillMode: VideoOutput.PreserveAspectFit }
                    }
                }
                // Where the picture is, as seen: the LUT lies on it. What the shutter keeps.
                Item {
                    id: picture

                    x: page.pictureRect.x
                    y: page.pictureRect.y
                    width: page.pictureRect.width
                    height: page.pictureRect.height

                    // With a LUT the picture is drawn through it: the preview hides, its copy goes in.
                    ShaderEffectSource {
                        id: live

                        anchors.fill: parent
                        visible: lut.active
                        sourceItem: lut.active ? film : null
                        sourceRect: page.pictureRect
                        live: true
                        hideSource: true
                    }
                    Loader {
                        id: lut

                        anchors.fill: parent
                        active: page.chain !== null && preview.item !== null

                        sourceComponent: KanteLutLayer {
                            objectName: "finderLut"
                            source: live
                            decode: "srgb"
                            matrix: page.chain.matrix
                            encode: page.chain.encode
                            lutSource: "file://" + page.chain.strip
                            lutSize: page.chain.size
                        }
                    }
                }
            }
            // Over the picture, not in it: the still keeps the frame's inside without its lines.
            KanteFrameGuide {
                id: guide

                objectName: "finderFrame"
                x: picture.x
                y: picture.y
                width: picture.width
                height: picture.height
                ratio: page.frameRatio
                sourceRatio: picture.height > 0 ? picture.width / picture.height : 1
                label: Texts.number(Math.round(page.frameRatio * 100) / 100) + " : 1"
            }
            PinchHandler {
                id: pinch

                property real from: 0

                target: null
                onActiveChanged: pinch.from = Finder.focal
                onActiveScaleChanged: Finder.setFocal(pinch.from * pinch.activeScale)
            }
        }
        Text {
            objectName: "finderNote"
            visible: page.note !== ""
            anchors.centerIn: parent
            width: parent.width * 0.7
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            text: page.note
            color: KanteStyle.stageTextColor
            font: KanteStyle.defaultFont
        }
    }

    ViewSheet {
        id: sheet

        look: page.look
        viewId: "picture"
        sections: ["picture", "lut", "format", "foot"]
        more: ({ format: { name: "ui.sucher.format", body: formatChoice }, foot: { name: "ui.sucher.foot", body: fieldChoice } })
        onLutChanged: page.read()
        canChart: false
        onChanged: (key, value) => page.change(key, value)
    }
    // The project's camera format.
    Component {
        id: formatChoice

        ChoiceList {
            wide: true
            choices: page.formats.map(f => ({ value: f.name, text: f.name }))
            current: page.format.name
            onChosen: value => page.setFormat(value)
        }
    }
    // What the line under a still says.
    Component {
        id: fieldChoice

        Flow {
            spacing: KanteStyle.unit(6)

            Repeater {
                model: page.fields

                KanteChip {
                    required property var modelData

                    objectName: "foot_" + modelData.key
                    height: KanteStyle.unit(48)
                    checkable: true
                    checked: modelData.shown
                    text: modelData.name
                    onClicked: page.toggle(modelData.key)
                }
            }
        }
    }
}
