import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// "Neue Einstellung" (Entwurf A3): a sheet over the take screen. The setup number is proposed,
// the questions of the level (HDRI?) are answered big, the lens can be changed at once. Nothing
// is made until "Zum Take": then the take, the answers and the lens are saved together. For a day
// without a take the sheet asks for picture and setup as well (LF-02); from a take the picture
// can be changed for a new scene.
Item {
    id: sheet

    required property var start
    // The take it starts from; "" for the first take of a day.
    property string takeId: ""
    property bool open: false
    // The answers and the lens chosen on the sheet, by field id.
    property var pending: ({})
    property var view: null
    // The setup was typed by the person: the proposal for the picture leaves it alone.
    property bool setupTyped: false

    signal closed()

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    // A row as the sheet shows it: what was chosen here replaces the view's value.
    function shown(row) {
        if (!(row.id in sheet.pending)) {
            return row
        }
        return Object.assign({}, row, { value: sheet.pending[row.id] })
    }

    function fill() {
        const rows = sheet.view ? sheet.view.fields.map(sheet.shown) : []
        answers.update(rows)
        lensRow.update(sheet.view && sheet.view.lens ? [sheet.shown(sheet.view.lens)] : [])
    }

    // The view again (a lens made meanwhile shows up); the answers given stay.
    function reread() {
        const day = sheet.start.shownDay
        sheet.view = Data.parse(sheet.takeId !== "" ? Vfx.newSetupView(sheet.takeId) : Vfx.firstSetupView(day))
        sheet.fill()
    }

    // The setup follows the picture typed (a rule of the services) until the person types it.
    function propose() {
        if (sheet.setupTyped || !sheet.view) {
            return
        }
        setup.text = Data.parse(Vfx.setupProposal(sheet.start.shownDay, picture.text))
    }

    function begin() {
        sheet.setupTyped = false
        sheet.pending = ({})
        sheet.reread()
        if (sheet.view) {
            picture.text = sheet.view.picture
            setup.text = sheet.view.proposed
        }
        // The first take of a day starts with the picture: typing begins at once.
        if (sheet.takeId === "") {
            Qt.callLater(() => picture.forceActiveFocus())
        }
    }

    // The take and its answers (HDRI, lens) in one call; the services decide where each answer
    // belongs and save once. The sheet stays open if the call fails. Answers given before this are
    // kept here only: they are lost if the app is closed first.
    function go() {
        const answers = JSON.stringify(sheet.pending)
        const setupName = setup.text.trim()
        let made = ""
        sheet.start.change(() => {
            made = sheet.takeId !== ""
                ? Vfx.newSetup(sheet.takeId, picture.text.trim(), setupName, answers)
                : Vfx.firstTake(sheet.start.shownDay, picture.text.trim(), setupName, answers)
            if (made !== "") {
                sheet.start.takeId = made
            }
        })
        if (made !== "") {
            sheet.closed()
        }
    }

    visible: open
    onOpenChanged: if (open) { sheet.begin() }

    Connections {
        target: Vfx
        function onRevisionChanged() {
            if (sheet.open && sheet.start.batch === 0) {
                sheet.reread()
            }
        }
    }

    KeyboardSpace {
        id: keyboard

        target: sheet
        flickable: sheetView
    }

    FieldsModel { id: answers }
    FieldsModel { id: lensRow }

    // The take screen behind stays visible, dimmed.
    Rectangle {
        anchors.fill: parent
        color: Qt.alpha(KanteStyle.backgroundColor, 0.93)

        TapHandler { onTapped: sheet.closed() }
    }

    KanteCard {
        id: card

        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.bottomMargin: keyboard.height
        implicitHeight: Math.min(sheet.height - keyboard.height, column.implicitHeight + KanteStyle.unit(32))
        height: implicitHeight
        color: KanteStyle.dialogColor
        barColor: KanteStyle.warningColor

        // A tap outside the typed input ends the typing; the keyboard goes (KeyboardSpace).
        TapHandler {
            onTapped: point => {
                const typing = card.Window.activeFocusItem
                if (!typing || typing.cursorPosition === undefined) {
                    return
                }
                const at = typing.mapFromItem(card, point.position.x, point.position.y)
                if (at.x < 0 || at.y < 0 || at.x > typing.width || at.y > typing.height) {
                    card.forceActiveFocus()
                }
            }
        }

        Flickable {
            id: sheetView

            anchors.fill: parent
            anchors.margins: KanteStyle.unit(16)
            anchors.topMargin: KanteStyle.unit(20)
            contentHeight: column.implicitHeight
            clip: true
            boundsBehavior: Flickable.StopAtBounds

            ColumnLayout {
                id: column

                width: parent.width
                spacing: KanteStyle.unit(12)

                RowLayout {
                    Layout.fillWidth: true

                    Text {
                        Layout.fillWidth: true
                        text: sheet.tr("vfx.level.new_setup")
                        color: KanteStyle.warningColor
                        font: KanteStyle.labelFont()
                    }
                    KanteButton {
                        size: KanteButton.Size.Large
                        emphasis: KanteButton.Emphasis.Quiet
                        text: "✕"
                        Accessible.name: sheet.tr("ui.cancel")
                        onClicked: sheet.closed()
                    }
                }

                // Picture, setup, take. Picture is the take's; a new scene types another.
                RowLayout {
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(8)

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Text {
                            text: sheet.tr("ui.slate.picture")
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.labelFont()
                        }
                        QQC2.TextField {
                            id: picture

                            Layout.fillWidth: true
                            background: Rectangle {
                                color: KanteStyle.sunkenColor
                                border.width: 1
                                border.color: KanteStyle.frameColor
                            }
                            leftPadding: KanteStyle.unit(8)
                            color: KanteStyle.strongTextColor
                            font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 2.4)
                            inputMethodHints: Qt.ImhNoPredictiveText | Qt.ImhPreferUppercase
                            validator: RegularExpressionValidator { regularExpression: /^[A-Za-z0-9]*$/ }
                            EnterKey.type: Qt.EnterKeyNext
                            onTextEdited: sheet.propose()
                            onAccepted: setup.forceActiveFocus()
                            Accessible.name: sheet.tr("ui.slate.picture")
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Text {
                            text: sheet.tr("ui.slate.setup")
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.labelFont()
                        }
                        QQC2.TextField {
                            id: setup

                            Layout.fillWidth: true
                            background: Rectangle {
                                color: KanteStyle.sunkenColor
                                border.width: 1
                                border.color: KanteStyle.frameColor
                            }
                            leftPadding: KanteStyle.unit(8)
                            color: KanteStyle.warningColor
                            font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 2.4)
                            inputMethodHints: Qt.ImhDigitsOnly
                            validator: RegularExpressionValidator { regularExpression: /^[0-9]*$/ }
                            onTextEdited: sheet.setupTyped = true
                            EnterKey.type: Qt.EnterKeyDone
                            onAccepted: {
                                setup.focus = false
                                Qt.inputMethod.hide()
                            }
                            Accessible.name: sheet.tr("ui.slate.setup")
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Text {
                            text: sheet.tr("ui.slate.take")
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.labelFont()
                        }
                        Text {
                            text: "1"
                            color: KanteStyle.strongTextColor
                            font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 2.4)
                        }
                    }
                }

                FieldList {
                    Layout.fillWidth: true
                    fields: answers
                    big: true
                    onEdited: (field, value) => {
                        sheet.pending[field] = value
                        sheet.fill()
                    }
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: lensRow
                    onEdited: (field, value) => {
                        sheet.pending[field] = value
                        sheet.fill()
                    }
                }
                Text {
                    visible: sheet.takeId !== ""
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    text: sheet.tr("ui.sheet.carried")
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.defaultFont
                }

                KanteButton {
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(60)
                    size: KanteButton.Size.Large
                    emphasis: KanteButton.Emphasis.Primary
                    enabled: setup.text.trim() !== "" && picture.text.trim() !== ""
                    text: sheet.tr("ui.sheet.go")
                    onClicked: sheet.go()
                }
            }
        }
    }
}
