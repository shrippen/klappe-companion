import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform

// What the meter says and does beside its views: the numbers, what is wrong (the worst first),
// the grey card, a new exposure and keeping the measurement. Its state is the meter page's.
ColumnLayout {
    id: panel

    // The meter page: carding, view, frame, answer, cameraNote and its commands.
    required property Item meter

    spacing: KanteStyle.unit(8)

    Text {
        visible: panel.meter.carding
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        text: Texts.t("ui.light.card_hint")
        color: KanteStyle.textColor
        font: KanteStyle.defaultFont
    }
    // Made with the first measurement.
    Loader {
        Layout.fillWidth: true
        active: panel.meter.view !== null
        visible: active && !panel.meter.carding

        sourceComponent: WallValues { view: panel.meter.view }
    }
    // The worst first; what does not fit scrolls.
    Flickable {
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.minimumHeight: KanteStyle.unit(24)
        contentHeight: notes.implicitHeight
        clip: true

        Column {
            id: notes

            width: parent.width
            spacing: KanteStyle.unit(4)

            Text {
                objectName: "meterAnswer"
                visible: panel.meter.answer !== ""
                width: parent.width
                wrapMode: Text.Wrap
                text: panel.meter.answer
                color: panel.meter.answerBad ? KanteStyle.warningColor : KanteStyle.positiveTextColor
                font: KanteStyle.defaultFont
            }
            Repeater {
                model: [panel.meter.cameraNote].concat(panel.meter.carding ? [] : (panel.meter.view?.notes ?? [])).filter(n => n !== "")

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
    RowLayout {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)

        KanteButton {
            objectName: "cardButton"
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Layout.preferredHeight: KanteStyle.unit(48)
            text: panel.meter.carding ? Texts.t("ui.cancel") : Texts.t("ui.light.card")
            onClicked: panel.meter.card()
        }
        KanteButton {
            objectName: "relockButton"
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Layout.preferredHeight: KanteStyle.unit(48)
            // Also after a failure: it opens a camera that was lost.
            enabled: FixedCamera.locked || FixedCamera.error !== ""
            text: Texts.t("ui.light.relock")
            onClicked: panel.meter.restart()
        }
    }
    KanteButton {
        objectName: "keepButton"
        Layout.fillWidth: true
        Layout.preferredHeight: KanteStyle.unit(56)
        size: KanteButton.Size.Large
        emphasis: KanteButton.Emphasis.Primary
        enabled: FixedCamera.locked && (panel.meter.carding ? panel.meter.frame !== "" : panel.meter.view !== null)
        text: panel.meter.carding ? Texts.t("ui.light.card_take") : Texts.t("ui.light.keep")
        onClicked: panel.meter.carding ? panel.meter.takeCard() : panel.meter.keep()
    }
}
