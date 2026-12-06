import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge

// LF-77: one VFX shot of the day's scenes: number and effect, what it needs, the takes, its
// state. Display only; Klappe owns the shot.
Item {
    id: card

    // A `DayShot` of the session.
    required property var shot

    implicitHeight: column.implicitHeight + 2 * KanteStyle.unit(12)

    KanteCard {
        anchors.fill: parent
        barColor: card.shot.state === "open" ? KanteStyle.warningColor : "transparent"
    }
    ColumnLayout {
        id: column

        anchors.fill: parent
        anchors.margins: KanteStyle.unit(12)
        spacing: KanteStyle.unit(4)

        RowLayout {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(8)

            Text {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: card.shot.number + (card.shot.name !== "" ? " · " + card.shot.name : "")
                color: KanteStyle.strongTextColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
            }
            KantePill {
                visible: card.shot.hdri
                status: KantePill.State.Review
                text: Texts.t("ui.shots.hdri")
            }
            KantePill {
                status: card.shot.state === "open" ? KantePill.State.Locked : KantePill.State.Done
                text: card.shot.state_text
            }
        }
        Text {
            visible: card.shot.effect !== ""
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: card.shot.effect
            color: KanteStyle.textColor
            font: KanteStyle.defaultFont
        }
        Text {
            visible: card.shot.points.length > 0
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.shots.needs") + " " + card.shot.points.join(", ")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.smallFont
        }
        Text {
            Layout.fillWidth: true
            text: card.shot.takes_text
            color: KanteStyle.mutedTextColor
            font: KanteStyle.smallFont
        }
    }
}
