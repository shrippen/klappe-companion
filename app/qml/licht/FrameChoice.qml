import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "views.js" as Views

// Which frame the picture's lines show: a preset, or a ratio typed as width and height, as the
// person has it: "2,00" to "1" or "1920" to "1080" (owner, 14.12.2026).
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

    function offer(r) {
        return Texts.number(Math.round(r * 100) / 100) + " : 1"
    }
    function take() {
        const r = Light.frameRatio(across.text, high.text)
        across.invalid = r === 0
        high.invalid = r === 0
        if (r > 0) {
            menu.chosen(r)
        }
    }

    // All in one row on a phone on its side.
    GridLayout {
        Layout.fillWidth: true
        columns: menu.wide ? Views.FRAMES.length : 2
        columnSpacing: KanteStyle.unit(8)
        rowSpacing: KanteStyle.unit(8)

        Repeater {
            model: Views.FRAMES

            KanteButton {
                required property var modelData

                objectName: "framePreset"
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                Layout.preferredHeight: KanteStyle.unit(48)
                emphasis: Math.abs(modelData.ratio - menu.ratio) < 0.005 ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                text: modelData.name !== "" ? modelData.name : menu.offer(modelData.ratio)
                onClicked: menu.chosen(modelData.ratio)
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
}
