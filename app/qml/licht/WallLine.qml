import QtQuick
import Kante
import Companion.Bridge
import "../shell/data.js" as Data

// What the meter says of a greenscreen, in one line over or under the picture: how even the wall is, its range, the
// wall against the grey card; below it what is wrong, the worst first. A tap shows the rest.
// It is as high as that without a warning too, so the picture above it stays still; opened, it grows
// upwards over what is there. Without a greenscreen only an answer comes up, for a moment.
//
//   ✓ 84 % in ±⅓ Blende   −0,9 … +0,4   ! −1,7 Wand gegen Graukarte
//   ! Links 0,9 Blenden zu dunkel (+2)
Rectangle {
    id: line

    objectName: "wallLine"

    // A greenscreen is measured: the line keeps its room.
    property bool measuring: true
    // The last measurement (`Light.measure`), null for none.
    property var view: null
    // What to say in place of the numbers ("Graukarte gemessen"), "" for nothing.
    property string answer: ""
    // What to do now ("Graukarte an den Platz der Person …"), while there is no answer.
    property string hint: ""
    property bool answerBad: false
    // What is wrong, the worst first.
    property var notes: []
    property bool opened: false

    readonly property real pad: KanteStyle.unit(8)

    visible: line.measuring || line.answer !== ""
    // At rest: the numbers and one warning.
    implicitHeight: !line.measuring ? 0 : Math.max(figures.height, oneLine.height) + column.spacing + oneLine.height + 2 * line.pad
    height: Math.max(line.implicitHeight, column.height + 2 * line.pad)
    y: line.implicitHeight - line.height
    color: Qt.alpha(KanteStyle.stageColor, line.height > line.implicitHeight ? 0.95 : 0.75)

    component Said: Text {
        color: KanteStyle.stageTextColor
        font: KanteStyle.defaultFont
    }

    function tone(tier) {
        return tier === "good" ? KanteStyle.readable(KanteStyle.positiveTextColor, KanteStyle.stageColor)
                               : KanteStyle.readable(KanteStyle.warningColor, KanteStyle.stageColor)
    }
    function sign(tier) {
        return tier === "good" ? "✓ " : "! "
    }

    Column {
        id: column

        x: line.pad
        y: line.pad
        width: line.width - 2 * line.pad
        spacing: KanteStyle.unit(2)

        Said {
            objectName: "meterAnswer"
            visible: text !== ""
            width: parent.width
            wrapMode: Text.Wrap
            text: line.answer !== "" ? line.answer : line.hint
            color: line.answer !== "" ? line.tone(line.answerBad ? "" : "good") : KanteStyle.stageTextColor
        }
        Flow {
            id: figures

            width: parent.width
            visible: line.view !== null
            spacing: KanteStyle.unit(14)

            Row {
                spacing: KanteStyle.unit(6)

                Said {
                    objectName: "evenFigure"
                    text: line.view ? line.sign(line.view.even_tier) + line.view.even : ""
                    color: line.tone(line.view?.even_tier)
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize * 1.2, true)
                }
                Said {
                    anchors.baseline: parent.children[0].baseline
                    text: Texts.t("ui.light.even")
                }
            }
            Said {
                text: line.view ? Data.fill(Texts.t("ui.light.range"), [line.view.low, line.view.high]) : ""
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            }
            Row {
                visible: (line.view?.key ?? "") !== ""
                spacing: KanteStyle.unit(6)

                Said {
                    objectName: "keyFigure"
                    text: line.view ? line.sign(line.view.key_tier) + line.view.key : ""
                    color: line.tone(line.view?.key_tier)
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize * 1.2, true)
                }
                Said {
                    anchors.baseline: parent.children[0].baseline
                    text: Texts.t("ui.light.key")
                }
            }
        }
        Repeater {
            model: line.opened ? line.notes : line.notes.slice(0, 1)

            Said {
                required property string modelData
                required property int index
                readonly property int more: line.opened ? 0 : line.notes.length - 1

                objectName: "wallNote"
                width: column.width
                wrapMode: Text.Wrap
                maximumLineCount: line.opened ? 10 : 1
                elide: Text.ElideRight
                text: "! " + modelData + (more > 0 ? " (+" + more + ")" : "")
            }
        }
    }
    Said {
        id: oneLine

        visible: false
        text: "X"
    }
    // Takes the touch: opened, it lies on the switches.
    MouseArea {
        anchors.fill: parent
        onClicked: line.opened = !line.opened
    }
}
