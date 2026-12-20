import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data

// A distance (focus, LF-14): a number with its unit beside it, or ∞ by its button. The unit is
// the value's own, else the one the project sets for new input; the bridge adds it. An empty
// field clears the value; text that is no number is marked and not saved. Old focus text that
// is no distance (LF-18: "Wand") is shown as it is, muted, until a distance replaces it.
CellFrame {
    id: cell

    // `{reach: 2.4, unit: "m", unit_text: "m"}`, `reach: "inf"` for ∞, old text as a string,
    // or null.
    readonly property var value: row.value ?? null
    readonly property string oldText: typeof value === "string" ? value : ""
    readonly property var reach: value && oldText === "" ? value.reach : null
    // Once something is typed, the unit it is saved in: the project's (LF-14); before, the
    // value's own, also while the field only has the focus.
    readonly property string projectUnit: row.kind && row.kind.unit ? row.kind.unit : ""
    readonly property string unit: reach !== null && !typed ? value.unit : projectUnit
    readonly property string projectUnitText: row.kind && row.kind.unit_text ? row.kind.unit_text : ""
    readonly property string unitText: reach !== null && !typed ? value.unit_text : projectUnitText

    // NF-04: the least size of a tap target for gloves.
    readonly property real touch: KanteStyle.unit(48)

    // Something was typed since the last save (not only focus in and out).
    property bool typed: false

    signal commit(var value, string owner)

    function save() {
        const typed = cell.typed
        const owner = typing.settle()
        cell.typed = false
        // Old text left as it was stays; emptied, it is cleared.
        if (cell.oldText !== "" && field.text === cell.oldText) {
            field.invalid = false
            return
        }
        const reach = field.text.trim() === Data.INFINITE_SIGN ? Data.INFINITE : Data.toNumber(field.text)
        field.invalid = reach === undefined
        // Focus in and out without typing is no input. What typed input saves (a carried
        // 8 ft with "8" typed is 8 m; the same distance again is nothing) the session decides.
        const untouched = !typed && reach === cell.reach && cell.oldText === ""
        if (reach === undefined || untouched) {
            return
        }
        cell.commit(reach, owner)
    }

    // ∞, or a number as the session writes it in the language (NF-07); "" for no value.
    function shown(reach) {
        if (reach === null || reach === undefined) {
            return ""
        }
        return reach === Data.INFINITE ? Data.INFINITE_SIGN : Texts.number(reach)
    }

    // ∞ by its button: no keyboard has the sign.
    function infinite() {
        field.text = Data.INFINITE_SIGN
        cell.save()
        field.focus = false
    }

    // A preset chosen from the bar: the value as the field's text, saved at once.
    function take(preset) {
        field.text = cell.shown(preset)
        cell.save()
        field.focus = false
    }

    rightMargin: infinity.width + KanteStyle.unit(6)
    markMargin: rightMargin
    editor: field
    shownText: cell.oldText !== "" ? cell.oldText : cell.shown(cell.reach)
    labelName: "cellLabel"
    showCarried: true
    onDue: cell.save()

    // Beside the label, not below: the cell is no higher than a number's (LF-15).
    side: KanteButton {
        id: infinity

        objectName: "infinityButton"
        anchors.right: parent.right
        anchors.rightMargin: KanteStyle.unit(2)
        anchors.verticalCenter: parent.verticalCenter
        width: cell.touch
        height: cell.touch
        leftPadding: 0
        rightPadding: 0
        size: KanteButton.Size.Large
        text: Data.INFINITE_SIGN
        Accessible.name: Texts.t("ui.focus.infinite")
        onClicked: cell.infinite()
    }

    RowLayout {
        Layout.fillWidth: true
        Layout.fillHeight: true
        spacing: KanteStyle.unit(4)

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
            color: invalid ? KanteStyle.negativeTextColor : ((cell.oldText !== "" || cell.row.carried === true) && !activeFocus ? KanteStyle.mutedTextColor : KanteStyle.strongTextColor)
            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            inputMethodHints: Qt.ImhFormattedNumbersOnly
            EnterKey.type: Qt.EnterKeyDone
            Accessible.name: cell.row.label ?? ""
            onTextEdited: {
                cell.typed = true
                cell.typing.typed()
            }
            onEditingFinished: cell.save()
            onAccepted: {
                field.focus = false
                Qt.inputMethod.hide()
            }
        }
        Text {
            visible: cell.unit !== "" && (cell.typed || (cell.reach !== Data.INFINITE && cell.oldText === ""))
            text: cell.unitText
            color: KanteStyle.mutedTextColor
            font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
        }
    }
}
