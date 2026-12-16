import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"
import "../shell/data.js" as Data

// Which frame the picture's lines show: a usual one, or one typed as width and height, as the
// person has it: "2,00" to "1" or "1920" to "1080" (owner, 14.12.2026). What is typed stays with
// the project, to be chosen again or removed.
ColumnLayout {
    id: menu

    property real ratio: 0
    // "Farbtafel einsenden" is offered (the meter's camera takes the chart; the Sucher's not).
    property bool canChart: true

    // A frame was chosen, width to height.
    signal chosen(real ratio)
    // "Farbtafel einsenden": the page shares the picture and opens the form.
    signal chart()

    readonly property bool wide: width >= KanteStyle.unit(420)

    spacing: KanteStyle.unit(8)

    property var frames: []

    function read() {
        menu.frames = Data.parse(Light.frames()) ?? []
    }
    function take() {
        const r = Light.addFrame(across.text, high.text)
        menu.read()
        across.invalid = r === 0
        high.invalid = r === 0
        if (r > 0) {
            menu.chosen(r)
        }
    }

    // All in one row on a phone on its side.
    GridLayout {
        Layout.fillWidth: true
        columns: menu.wide ? usual.count : 2
        columnSpacing: KanteStyle.unit(8)
        rowSpacing: KanteStyle.unit(8)

        Repeater {
            id: usual

            model: menu.frames.filter(f => f.id === "")

            KanteButton {
                required property var modelData

                objectName: "framePreset"
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                Layout.preferredHeight: KanteStyle.unit(48)
                emphasis: Math.abs(modelData.ratio - menu.ratio) < 0.005 ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                text: modelData.text
                onClicked: menu.chosen(modelData.ratio)
            }
        }
    }
    Flow {
        visible: own.count > 0
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)

        Repeater {
            id: own

            model: menu.frames.filter(f => f.id !== "")

            Row {
                required property var modelData

                spacing: 0

                KanteButton {
                    objectName: "frameOwn"
                    height: KanteStyle.unit(48)
                    emphasis: Math.abs(modelData.ratio - menu.ratio) < 0.005 ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                    text: modelData.text
                    onClicked: menu.chosen(modelData.ratio)
                }
                KanteButton {
                    objectName: "frameRemove"
                    width: Math.max(implicitWidth, KanteStyle.unit(48))
                    height: KanteStyle.unit(48)
                    text: "×"
                    Accessible.name: Data.fill(Texts.t("ui.light.frame.remove"), [modelData.text])
                    onClicked: {
                        Light.removeFrame(modelData.id)
                        menu.read()
                    }
                }
            }
        }
    }
    KanteSectionLabel {
        Layout.fillWidth: true
        text: Texts.t("ui.light.frame.free")
    }
    GridLayout {
        Layout.fillWidth: true
        columns: menu.wide ? 2 : 1
        columnSpacing: KanteStyle.unit(24)
        rowSpacing: KanteStyle.unit(8)

        RowLayout {
            spacing: KanteStyle.unit(6)

            KanteTextField {
                id: across

                objectName: "frameWidth"
                Layout.preferredWidth: KanteStyle.unit(90)
                placeholderText: Texts.t("ui.light.frame.width")
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                onAccepted: menu.take()
            }
            Text {
                text: ":"
                color: KanteStyle.textColor
                font: KanteStyle.defaultFont
            }
            KanteTextField {
                id: high

                objectName: "frameHeight"
                Layout.preferredWidth: KanteStyle.unit(90)
                placeholderText: Texts.t("ui.light.frame.height")
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                onAccepted: menu.take()
            }
            KanteButton {
                objectName: "frameTake"
                Layout.preferredHeight: KanteStyle.unit(48)
                text: "✓"
                Accessible.name: Texts.t("ui.light.frame.take")
                onClicked: menu.take()
            }
        }
        // A chart photo teaches the app this phone's colours (owner, 14.12.2026).
        KanteButton {
            objectName: "sendChart"
            visible: menu.canChart
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(48)
            text: Texts.t("ui.light.chart_send")
            onClicked: menu.chart()
        }
    }

    // A sync may bring one.
    Reread {
        page: menu
        source: Shell
        ready: Shell.ready
        onReread: menu.read()
    }
}
