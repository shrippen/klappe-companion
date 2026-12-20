import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data

// A number with its unit fixed beside it, the digit keyboard, a comma on screen in German and
// a number to the bridge (NF-04, NF-07). An empty field clears the value; text that is no
// number is marked and not saved.
CellFrame {
    id: cell

    readonly property var value: row.value
    readonly property string unit: row.kind && row.kind.unit ? row.kind.unit : ""
    // A unit like "f/" stands before the number.
    readonly property bool unitFirst: row.kind && row.kind.unit_first ? true : false

    signal commit(var value, string owner)

    function save() {
        const owner = typing.settle()
        const number = Data.toNumber(field.text)
        field.invalid = number === undefined
        if (number === undefined || number === cell.value) {
            return
        }
        cell.commit(number, owner)
    }

    // A number as the session writes it in the language (NF-07); "" for no value.
    function shown(number) {
        if (number === null || number === undefined) {
            return ""
        }
        return Texts.number(number)
    }

    // A preset chosen from the bar: the value as the field's text, saved at once.
    function take(preset) {
        field.text = cell.shown(preset)
        cell.save()
        field.focus = false
    }

    editor: field
    shownText: cell.shown(cell.value)
    labelName: "cellLabel"
    showCarried: true
    onDue: cell.save()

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

            objectName: "valueField"
            property bool invalid: false

            Layout.fillWidth: true
            Layout.fillHeight: true
            leftPadding: 0
            // Android's style keeps room above and below, which cut the value.
            topPadding: 0
            bottomPadding: 0
            background: null
            // A carried value is paler until it is typed in.
            color: invalid ? KanteStyle.negativeTextColor : (cell.row.carried === true && !activeFocus ? KanteStyle.mutedTextColor : KanteStyle.strongTextColor)
            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            inputMethodHints: Qt.ImhFormattedNumbersOnly
            EnterKey.type: Qt.EnterKeyDone
            Accessible.name: cell.row.label ?? ""
            onTextEdited: {
                cell.typing.typed()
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
