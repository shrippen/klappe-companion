import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "views.js" as Views

// The menu of the picture's view: which frame its lines show. A preset, or a ratio typed as width
// and height, as the person has it: "2,00" to "1" or "1920" to "1080" (owner, 14.12.2026).
KantePopover {
    id: menu

    property real ratio: 0
    // "Farbtafel einsenden" is offered (the meter's camera takes the chart; the viewfinder's not).
    property bool canChart: true

    // A frame was chosen, width to height.
    signal chosen(real ratio)
    // "Farbtafel einsenden": the page shares the picture and opens the form.
    signal chart()

    title: Texts.t("ui.light.frame.title")

    function offer(r) {
        return Texts.number(Math.round(r * 100) / 100) + " : 1"
    }
    function take() {
        const r = Light.frameRatio(wide.text, high.text)
        wide.invalid = r === 0
        high.invalid = r === 0
        if (r > 0) {
            menu.chosen(r)
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(4)

        // Three a row: the menu fits a phone on its side.
        GridLayout {
            Layout.fillWidth: true
            columns: 3
            columnSpacing: KanteStyle.unit(4)
            rowSpacing: KanteStyle.unit(4)

            Repeater {
                model: Views.FRAMES

                KanteButton {
                    required property var modelData

                    objectName: "framePreset"
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(48)
                    emphasis: Math.abs(modelData.ratio - menu.ratio) < 0.005 ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Quiet
                    text: modelData.name !== "" ? modelData.name : menu.offer(modelData.ratio)
                    onClicked: menu.chosen(modelData.ratio)
                }
            }
        }
        KanteSectionLabel {
            Layout.fillWidth: true
            text: Texts.t("ui.light.frame.free")
        }
        RowLayout {
            spacing: KanteStyle.unit(6)

            KanteTextField {
                id: wide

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
            onClicked: {
                menu.close()
                menu.chart()
            }
        }
    }
}
