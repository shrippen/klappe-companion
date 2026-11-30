import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// A time of day, "21:30", with the button "jetzt" (LF-13, LF-30). The bridge takes "HH:MM" or
// "now" and keeps the date.
CutButton {
    id: cell

    property var row: ({})
    property bool big: false
    readonly property string value: Data.clock(row.value)

    signal commit(var value)

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    function save() {
        saveTimer.stop()
        const text = Data.padClock(field.text.trim())
        field.invalid = text !== "" && !Data.validClock(text)
        if (field.invalid || text === cell.value) {
            return
        }
        cell.commit(text === "" ? null : text)
    }

    implicitHeight: KanteStyle.unit(big ? 72 : 54)
    tappable: false
    edge: row.gap ? KanteStyle.warningColor : (row.changed ? KanteStyle.focusColor : "transparent")
    mark: row.changed ? "Δ" : ""

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: KanteStyle.unit(10)
        anchors.rightMargin: KanteStyle.unit(10)
        spacing: 0

        Text {
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(6)
            text: cell.row.short ?? cell.row.label ?? ""
            elide: Text.ElideRight
            color: cell.row.gap ? KanteStyle.warningColor : KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
        }
        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: KanteStyle.unit(4)

            QQC2.TextField {
                id: field

                property bool invalid: false

                Layout.fillWidth: true
                Layout.fillHeight: true
                leftPadding: 0
                background: null
                color: invalid ? KanteStyle.negativeTextColor : KanteStyle.focusColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                inputMethodHints: Qt.ImhPreferNumbers
                Accessible.name: cell.row.label ?? ""
                Binding on text {
                    when: !field.activeFocus
                    value: cell.value
                    restoreMode: Binding.RestoreNone
                }
                onTextEdited: saveTimer.restart()
                onEditingFinished: cell.save()
            }
            KanteButton {
                Layout.alignment: Qt.AlignVCenter
                emphasis: KanteButton.Emphasis.Quiet
                text: cell.tr("ui.now")
                onClicked: cell.commit("now")
            }
        }
    }
    Timer {
        id: saveTimer

        interval: Data.SAVE_DELAY_MS
        onTriggered: cell.save()
    }
}
