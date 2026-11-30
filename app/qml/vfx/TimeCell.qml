import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// A time with its date (LF-13, LF-30): the date (03.12.) with a step back and forth, the clock
// (21:30), and "jetzt", which sets both. Nothing is guessed about the day: with no time yet the
// date starts as the row's `default_date` (the services decide it) and the time is saved when a
// clock is typed. An empty clock clears the time. The bridge takes
// "2026-12-03 21:30" or "now".
CutButton {
    id: cell

    property var row: ({})
    property bool big: false
    // "2026-12-03": the date shown while there is no time, from the services.
    readonly property string defaultDate: row.default_date ?? ""
    // Who the value is for, and who it was when the person began to type.
    property string owner: ""
    property string editOwner: ""
    // The date the person stepped to while there is no time to carry it.
    property string picked: ""
    readonly property string value: Data.clock(row.value)
    readonly property string date: row.value ? Data.dateOf(row.value) : (picked !== "" ? picked : defaultDate)

    signal commit(var value, string owner)

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    function save() {
        saveTimer.stop()
        const owner = cell.editOwner !== "" ? cell.editOwner : cell.owner
        cell.editOwner = ""
        const text = Data.padClock(field.text.trim())
        field.invalid = text !== "" && !Data.validClock(text)
        if (field.invalid || text === cell.value) {
            return
        }
        // Without a date there is nothing to save yet.
        if (text !== "" && cell.date === "") {
            return
        }
        cell.commit(text === "" ? null : Data.join(cell.date, text), owner)
    }

    // The date one day on or back: kept with the clock if there is a time, else only shown.
    function step(days) {
        const next = Data.addDays(cell.date, days)
        if (!cell.row.value) {
            cell.picked = next
            return
        }
        cell.commit(Data.join(next, cell.value), cell.owner)
    }

    onOwnerChanged: picked = ""

    implicitHeight: KanteStyle.unit(76)
    tappable: false
    edge: row.gap ? KanteStyle.warningColor : (row.changed ? KanteStyle.focusColor : "transparent")
    mark: row.changed ? "Δ" : ""

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: KanteStyle.unit(10)
        anchors.rightMargin: KanteStyle.unit(6)
        spacing: 0

        Text {
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(4)
            text: cell.row.short ?? cell.row.label ?? ""
            elide: Text.ElideRight
            color: cell.row.gap ? KanteStyle.warningColor : KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
        }
        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: KanteStyle.unit(2)

            CutButton {
                implicitWidth: KanteStyle.unit(48)
                implicitHeight: KanteStyle.unit(48)
                color: KanteStyle.tint1Color
                accessibleName: cell.tr("ui.time.day_before")
                onClicked: cell.step(-1)

                Text {
                    anchors.centerIn: parent
                    text: "−"
                    color: KanteStyle.textColor
                    font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 1.2)
                }
            }
            Text {
                Layout.preferredWidth: KanteStyle.unit(64)
                horizontalAlignment: Text.AlignHCenter
                text: Data.dayMonth(cell.date, cell.tr("ui.date.day_month"))
                color: KanteStyle.focusColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
            }
            CutButton {
                implicitWidth: KanteStyle.unit(48)
                implicitHeight: KanteStyle.unit(48)
                color: KanteStyle.tint1Color
                accessibleName: cell.tr("ui.time.day_after")
                onClicked: cell.step(1)

                Text {
                    anchors.centerIn: parent
                    text: "+"
                    color: KanteStyle.textColor
                    font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 1.2)
                }
            }
            QQC2.TextField {
                id: field

                property bool invalid: false

                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumWidth: KanteStyle.unit(60)
                leftPadding: 0
                rightPadding: 0
                horizontalAlignment: Text.AlignHCenter
                background: null
                color: invalid ? KanteStyle.negativeTextColor : KanteStyle.strongTextColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                inputMethodHints: Qt.ImhPreferNumbers
                Accessible.name: cell.row.label ?? ""
                Binding on text {
                    when: !field.activeFocus
                    value: cell.value
                    restoreMode: Binding.RestoreNone
                }
                onTextEdited: {
                    if (cell.editOwner === "") {
                        cell.editOwner = cell.owner
                    }
                    saveTimer.restart()
                }
                onEditingFinished: cell.save()
            }
            KanteButton {
                Layout.alignment: Qt.AlignVCenter
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Quiet
                text: cell.tr("ui.now")
                onClicked: cell.commit("now", cell.owner)
            }
        }
    }
    Timer {
        id: saveTimer

        interval: Data.SAVE_DELAY_MS
        onTriggered: cell.save()
    }
}
