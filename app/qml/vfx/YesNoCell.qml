import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// A question with the two answers Yes and No. Big: the question above two large buttons (the
// sheet of a new setup); small: question and answers in one row. Tapping the chosen answer
// again clears it. A changed value (LF-12) carries the sign Δ before the question.
Item {
    id: cell

    property var row: ({})
    property bool big: false
    readonly property var answer: row.value

    signal commit(var value)

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    implicitHeight: big ? column.implicitHeight : KanteStyle.unit(48)

    function pick(value) {
        cell.commit(cell.answer === value ? null : value)
    }

    component Answer: CutButton {
        id: button

        required property bool value
        required property string text

        Layout.fillWidth: true
        Layout.preferredHeight: cell.big ? KanteStyle.unit(96) : KanteStyle.unit(48)
        color: cell.answer === value ? (value ? KanteStyle.primaryColor : KanteStyle.tint2Color) : KanteStyle.cardColor
        accessibleName: text
        onClicked: cell.pick(value)

        Text {
            anchors.centerIn: parent
            text: button.text
            color: cell.answer === button.value && button.value ? KanteStyle.primaryTextColor : KanteStyle.textColor
            font: KanteStyle.headingFont(cell.big ? KanteStyle.defaultFont.pointSize * 1.6 : KanteStyle.defaultFont.pointSize)
        }
    }

    ColumnLayout {
        id: column

        visible: cell.big
        anchors.left: parent.left
        anchors.right: parent.right
        spacing: KanteStyle.unit(8)

        QQC2.Label {
            Layout.fillWidth: true
            text: (cell.row.changed ? "Δ  " : "") + (cell.row.label ?? "")
            wrapMode: Text.Wrap
            font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 1.4)
            color: KanteStyle.strongTextColor
        }
        Text {
            visible: cell.row.gap === true
            text: cell.tr("ui.missing")
            color: KanteStyle.warningColor
            font: KanteStyle.labelFont()
        }
        RowLayout {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(8)

            Answer { value: false; text: cell.tr("ui.no") }
            Answer { value: true; text: cell.tr("ui.yes") }
        }
    }

    RowLayout {
        visible: !cell.big
        anchors.fill: parent
        spacing: KanteStyle.unit(6)

        QQC2.Label {
            Layout.fillWidth: true
            text: (cell.row.changed ? "Δ  " : "") + (cell.row.label ?? "") + (cell.row.gap === true ? "  ·  " + cell.tr("ui.missing") : "")
            wrapMode: Text.Wrap
            maximumLineCount: 2
            elide: Text.ElideRight
            color: cell.row.gap === true ? KanteStyle.warningColor : KanteStyle.textColor
        }
        Answer { Layout.fillWidth: false; Layout.preferredWidth: KanteStyle.unit(72); value: false; text: cell.tr("ui.no") }
        Answer { Layout.fillWidth: false; Layout.preferredWidth: KanteStyle.unit(72); value: true; text: cell.tr("ui.yes") }
    }
}
