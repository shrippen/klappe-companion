import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data
import "../shell"

// A distance (focus, LF-14): a number with its unit beside it, or ∞ by its button. The unit is
// the value's own, else the one the project sets for new input; the bridge adds it. An empty
// field clears the value; text that is no number is marked and not saved. Old focus text that
// is no distance (LF-18: "Wand") is shown as it is, muted, until a distance replaces it.
CutButton {
    id: cell

    property var row: ({})
    property bool big: false
    // `{reach: 2.4, unit: "m"}`, `reach: "inf"` for ∞, old text as a string, or null.
    readonly property var value: row.value ?? null
    readonly property string oldText: typeof value === "string" ? value : ""
    readonly property var reach: value && oldText === "" ? value.reach : null
    // Once something is typed, the unit it is saved in: the project's (LF-14); before, the
    // value's own, also while the field only has the focus.
    readonly property string projectUnit: row.kind && row.kind.unit ? row.kind.unit : ""
    readonly property string unit: reach !== null && !typed ? value.unit : projectUnit
    readonly property bool focused: field.activeFocus

    // Who the value is for, as the field's list names it, and who it was when the person
    // began to type: a tap on another splat or take must not move typed text.
    property string owner: ""
    property string editOwner: ""
    // Something was typed since the last save (not only focus in and out).
    property bool typed: false

    signal commit(var value, string owner)

    function save() {
        saveTimer.stop()
        const typed = cell.typed
        const owner = cell.editOwner !== "" ? cell.editOwner : cell.owner
        cell.editOwner = ""
        cell.typed = false
        // Old text left as it was stays; emptied, it is cleared.
        if (cell.oldText !== "" && field.text === cell.oldText) {
            field.invalid = false
            return
        }
        const reach = field.text.trim() === Data.INFINITE_SIGN ? Data.INFINITE : Data.toNumber(field.text)
        field.invalid = reach === undefined
        // The same number typed beside the project's unit is new input when the value had
        // another unit (a carried 8 ft, "8" typed beside "m"): saved in the project's unit.
        const sameUnit = cell.value === null || cell.value.unit === cell.projectUnit
        const unchanged = reach === cell.reach && cell.oldText === "" && (sameUnit || !typed)
        if (reach === undefined || unchanged) {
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
        saveTimer.stop()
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

            QQC2.TextField {
                id: field

                property bool invalid: false

                Layout.fillWidth: true
                Layout.fillHeight: true
                leftPadding: 0
                background: null
                color: invalid ? KanteStyle.negativeTextColor : (cell.oldText !== "" && !activeFocus ? KanteStyle.mutedTextColor : KanteStyle.strongTextColor)
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                EnterKey.type: Qt.EnterKeyDone
                Accessible.name: cell.row.label ?? ""
                Binding on text {
                    when: !field.activeFocus
                    value: cell.oldText !== "" ? cell.oldText : cell.shown(cell.reach)
                    restoreMode: Binding.RestoreNone
                }
                onTextEdited: {
                    cell.typed = true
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
                visible: cell.unit !== "" && (cell.typed || (cell.reach !== Data.INFINITE && cell.oldText === ""))
                text: Texts.t("ui.unit." + cell.unit)
                color: KanteStyle.mutedTextColor
                font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
            }
            KanteButton {
                size: KanteButton.Size.Small
                text: Data.INFINITE_SIGN
                Accessible.name: Texts.t("ui.focus.infinite")
                onClicked: cell.infinite()
            }
        }
    }
    Timer {
        id: saveTimer

        interval: Data.SAVE_DELAY_MS
        onTriggered: cell.save()
    }
}
