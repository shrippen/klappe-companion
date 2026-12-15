import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// "Neue Einstellung" (Entwurf A3): a sheet over the take screen. The setup number is proposed,
// the questions of the level (HDRI?) are answered big, the lens can be changed at once. Nothing
// is made until "Zum Take": then the take, the answers and the lens are saved together. For a day
// without a take the sheet asks for picture and setup as well (LF-02); from a take the picture
// can be changed for a new scene.
Item {
    id: sheet

    objectName: "newSetupSheet"

    required property var start
    // The take it starts from; "" for the first take of a day.
    property string takeId: ""
    property bool open: false
    // The answers and the lens chosen on the sheet, by field id.
    property var pending: ({})
    property var view: null
    // The setup was typed by the person: the proposal for the picture leaves it alone.
    property bool setupTyped: false
    // The shot row for the typed picture and setup (null without a Klappe link), and the shot
    // the person typed or tapped: until then the row's proposal stands (LF-73).
    property var shotRow: null
    property bool shotTyped: false
    property string shotText: ""

    signal closed()
    // The new take is there and shown.
    signal made()

    // The shot row again for the picture and setup typed; its suggestions follow the picture.
    function readShot() {
        sheet.shotRow = Data.parse(Vfx.shotRow(picture.text.trim(), setup.text.trim(), ""))
        sheet.fill()
    }

    // The row of an answer not yet saved as the session builds it (clock of a time, text of a
    // filter); null when the session gives none.
    function answerRow(field, value) {
        return Data.parse(Vfx.setupRow(sheet.start.shownDay, field, JSON.stringify(value)))
    }

    // A row as the sheet shows it: what was chosen here, as the session shows it, replaces the
    // view's row.
    function shown(row) {
        if (!(row.id in sheet.pending)) {
            return row
        }
        const given = sheet.answerRow(row.id, sheet.pending[row.id])
        if (given) {
            return Object.assign({}, row, { value: given.value, shown: given.shown })
        }
        return Object.assign({}, row, { value: sheet.pending[row.id] })
    }

    // An answer is kept as sent; "jetzt" becomes the moment the person saw (the session's), so the
    // take gets that time and not the one of "Zum Take".
    function answer(field, value) {
        const given = value === Data.NOW ? sheet.answerRow(field, value) : null
        sheet.pending[field] = given ? given.value : value
        sheet.fill()
    }

    function fill() {
        const rows = sheet.view ? sheet.view.fields.map(sheet.shown) : []
        answers.update(rows)
        lensRow.update(sheet.view && sheet.view.lens ? [sheet.shown(sheet.view.lens)] : [])
        const shot = sheet.shotRow
            ? [Object.assign({}, sheet.shotRow, { value: sheet.shotTyped ? sheet.shotText : sheet.shotRow.value })]
            : []
        shotField.update(shot)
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

    // A tap marks the old number, so the first digit replaces it (QA Q4-07). Later: the tap that
    // gave the focus still sets the cursor.
    function markAll(field) {
        if (field.activeFocus) {
            Qt.callLater(field.selectAll)
        }
    }

    function typedPicture() {
        sheet.propose()
        sheet.readShot()
    }

    function typedSetup() {
        sheet.setupTyped = true
        sheet.readShot()
    }

    function begin() {
        sheet.setupTyped = false
        sheet.shotTyped = false
        sheet.shotText = ""
        sheet.pending = ({})
        sheet.reread()
        if (sheet.view) {
            picture.text = sheet.view.picture
            setup.text = sheet.view.proposed
        }
        sheet.readShot()
        // The first take of a day starts with the picture: typing begins at once.
        if (sheet.takeId === "") {
            Qt.callLater(() => picture.forceActiveFocus())
        }
    }

    // The take and its answers (HDRI, lens) in one call; the services decide where each answer
    // belongs and save once. The sheet stays open if the call fails. Answers given before this are
    // kept here only: they are lost if the app is closed first.
    function go() {
        // A typed shot goes with the answers; without one the session takes its proposal.
        const shot = sheet.shotTyped ? { shot: sheet.shotText } : {}
        const answers = JSON.stringify(Object.assign({}, sheet.pending, shot))
        const setupName = setup.text.trim()
        let takeId = ""
        sheet.start.change(() => {
            takeId = sheet.takeId !== ""
                ? Vfx.newSetup(sheet.takeId, picture.text.trim(), setupName, answers)
                : Vfx.firstTake(sheet.start.shownDay, picture.text.trim(), setupName, answers)
            if (takeId !== "") {
                sheet.start.takeId = takeId
            }
        })
        if (takeId !== "") {
            sheet.closed()
            sheet.made()
        }
    }

    visible: open
    onOpenChanged: if (open) { sheet.begin() }

    Connections {
        target: Shell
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
    FieldsModel { id: shotField }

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
                        text: Texts.t("vfx.level.new_setup")
                        color: KanteStyle.warningColor
                        font: KanteStyle.labelFont()
                    }
                    KanteButton {
                        size: KanteButton.Size.Large
                        emphasis: KanteButton.Emphasis.Quiet
                        text: "✕"
                        Accessible.name: Texts.t("ui.cancel")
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
                            text: Texts.t("ui.slate.picture")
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
                            onTextEdited: sheet.typedPicture()
                            onActiveFocusChanged: sheet.markAll(picture)
                            onAccepted: setup.forceActiveFocus()
                            Accessible.name: Texts.t("ui.slate.picture")
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Text {
                            text: Texts.t("ui.slate.setup")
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
                            onTextEdited: sheet.typedSetup()
                            onActiveFocusChanged: sheet.markAll(setup)
                            EnterKey.type: Qt.EnterKeyDone
                            onAccepted: {
                                setup.focus = false
                                Qt.inputMethod.hide()
                            }
                            Accessible.name: Texts.t("ui.slate.setup")
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Text {
                            text: Texts.t("ui.slate.take")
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

                // The shot of the setup (LF-73): the plan's shots of the scene as chips.
                FieldList {
                    Layout.fillWidth: true
                    fields: shotField
                    onEdited: (field, value) => {
                        sheet.shotText = value
                        sheet.shotTyped = true
                        sheet.fill()
                    }
                    onSuggesting: (row, cell, focused) => chips.follow(row, cell, focused)
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: answers
                    big: true
                    onEdited: (field, value) => sheet.answer(field, value)
                    onSuggesting: (row, cell, focused) => chips.follow(row, cell, focused)
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: lensRow
                    onEdited: (field, value) => sheet.answer(field, value)
                }
                Text {
                    visible: sheet.takeId !== ""
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    text: Texts.t("ui.sheet.carried")
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.defaultFont
                }

                KanteButton {
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(60)
                    size: KanteButton.Size.Large
                    emphasis: KanteButton.Emphasis.Primary
                    enabled: setup.text.trim() !== "" && picture.text.trim() !== ""
                    text: Texts.t("ui.sheet.go")
                    onClicked: sheet.go()
                }
            }
        }
    }

    // The shots of the scene sit right above the keyboard while the shot is typed in.
    SuggestionBar {
        id: chips

        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: card.top
    }
}
