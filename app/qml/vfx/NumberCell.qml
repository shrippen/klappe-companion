import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// A number with its unit fixed beside it, the digit keyboard, a comma on screen in German and
// a number to the bridge (NF-04, NF-07). An empty field clears the value; text that is no
// number is marked and not saved.
CutButton {
    id: cell

    property var row: ({})
    property bool big: false
    readonly property var value: row.value
    readonly property string unit: row.kind && row.kind.unit ? row.kind.unit : ""
    // A unit like "f/" stands before the number.
    readonly property bool unitFirst: row.kind && row.kind.unit_first ? true : false
    readonly property bool focused: field.activeFocus

    // Who the value is for, as the field's list names it, and who it was when the person
    // began to type: a tap on another splat or take must not move typed text.
    property string owner: ""
    property string editOwner: ""

    signal commit(var value, string owner)

    function save() {
        saveTimer.stop()
        const owner = cell.editOwner !== "" ? cell.editOwner : cell.owner
        cell.editOwner = ""
        const number = Data.toNumber(field.text)
        field.invalid = number === undefined
        if (number === undefined || number === cell.value) {
            return
        }
        cell.commit(number, owner)
    }

    // A number as the session writes it in the language (NF-07); "" for no value.
    function shown(number) {
        const language = Texts.language
        if (number === null || number === undefined) {
            return ""
        }
        return Data.parse(Vfx.numberText(number)) ?? ""
    }

    // A preset chosen from the bar: the value as the field's text, saved at once.
    function take(preset) {
        field.text = cell.shown(preset)
        cell.save()
        field.focus = false
    }

    implicitHeight: KanteStyle.unit(big ? 72 : 52)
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

            Text {
                visible: cell.unit !== "" && cell.unitFirst
                text: cell.unit
                color: KanteStyle.mutedTextColor
                font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
            }
            QQC2.TextField {
                id: field

                property bool invalid: false

                Layout.fillWidth: true
                Layout.fillHeight: true
                leftPadding: 0
                background: null
                color: invalid ? KanteStyle.negativeTextColor : KanteStyle.strongTextColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                EnterKey.type: Qt.EnterKeyDone
                Accessible.name: cell.row.label ?? ""
                Binding on text {
                    when: !field.activeFocus
                    value: cell.shown(cell.value)
                    restoreMode: Binding.RestoreNone
                }
                onTextEdited: {
                    if (cell.editOwner === "") {
                        cell.editOwner = cell.owner
                    }
                    saveTimer.restart()
                }
                onEditingFinished: cell.save()
                onAccepted: {
                    field.focus = false
                    Qt.inputMethod.hide()
                }
            }
            Text {
                visible: cell.unit !== "" && !cell.unitFirst
                text: cell.unit
                color: KanteStyle.mutedTextColor
                font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
            }
        }
    }
    Timer {
        id: saveTimer

        interval: Data.SAVE_DELAY_MS
        onTriggered: cell.save()
    }
}
