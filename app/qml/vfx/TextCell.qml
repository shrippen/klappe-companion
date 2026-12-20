import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante

// A text: label above, the field in a tile. Saved while typing (at most 0.5 s after the last
// key) and when left (NF-02). The field is shown from the view only while it has no focus,
// so a re-read never moves the cursor.
CellFrame {
    id: cell

    readonly property string value: row.value ?? ""
    // The value as written in the language (a shutter has a decimal sign).
    readonly property string shown: row.shown ?? value

    signal commit(var value, string owner)

    function save() {
        const owner = typing.settle()
        if (field.text !== cell.shown) {
            cell.commit(field.text, owner)
        }
    }

    // A preset chosen from the bar: the value as the field's text, saved at once.
    function take(preset) {
        field.text = String(preset)
        cell.save()
        field.focus = false
    }

    editor: field
    shownText: shown
    labelName: "cellLabel"
    showCarried: true
    onDue: cell.save()

    QQC2.TextField {
        id: field

        Layout.fillWidth: true
        Layout.fillHeight: true
        leftPadding: 0
        // Android's style keeps room above and below, which cut the value.
        topPadding: 0
        bottomPadding: 0
        background: null
        // A carried value is paler until it is typed in.
        color: cell.row.carried === true && !activeFocus ? KanteStyle.mutedTextColor : KanteStyle.strongTextColor
        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
        Accessible.name: cell.row.label ?? ""
        EnterKey.type: Qt.EnterKeyDone
        onTextEdited: {
            cell.typing.typed()
        }
        onEditingFinished: cell.save()
        onAccepted: {
            field.focus = false
            Qt.inputMethod.hide()
        }
    }
}
