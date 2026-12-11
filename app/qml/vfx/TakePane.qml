import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "media.js" as Media
import "../shell"

// The take screen (Entwurf A2): the slate on top, the template's fields below, grouped by how
// they are entered (checks and yes/no, lens, choice, numbers, texts and times), "Neue
// Einstellung" and "Nächster Take" at the bottom. One screen for every take: the next take is
// a command and a new read of the view, not a new page (NF-08).
Item {
    id: pane

    objectName: "takePane"

    required property var start
    property bool active: false
    property bool stale: true
    property bool sheetOpen: false
    // The sheet has been opened once: it is made and stays.
    property bool sheetMade: false
    onSheetOpenChanged: {
        if (pane.sheetOpen) {
            pane.sheetMade = true
        }
    }
    // The shown take's view, null when the day has none.
    property var view: null
    readonly property string takeId: start.shownTake
    readonly property int changedCount: view ? view.changed_count : 0
    // A number carried over stands in the take: the line of signs explains its "=".
    readonly property bool carries: view ? view.fields.some(f => f.carried === true || f.pair?.carried === true) : false

    // The session names each field's group (`kind.group`); the order inside a group is the
    // template's.
    readonly property var groups: ({
        "checks": checks, "lens": lens, "choices": choices, "numbers": numbers, "texts": texts
    })

    function refreshIfStale() {
        if (!pane.stale || !pane.active) {
            return
        }
        pane.stale = false
        pane.load()
    }
    onActiveChanged: refreshIfStale()

    function load() {
        // From the start page itself: this pane's own `takeId` follows it a moment later.
        const id = pane.start.shownTake
        const next = id !== "" ? Data.parse(Vfx.takeView(id)) : null
        pane.view = next
        const rows = next ? next.fields : []
        for (const name of Object.keys(pane.groups)) {
            pane.groups[name].update(rows.filter(r => r.kind.group === name))
        }
        setupFields.update(next ? next.setup_fields : [])
        shotField.update(next && next.shot ? [next.shot] : [])
        splatField.update(next && next.splat ? [next.splat] : [])
    }

    // A gap filled in on an earlier take: offer it to the later takes that copied the gap
    // (QA Q3-05).
    function offerFill(field, target) {
        const count = Vfx.gapFollowers(target, field)
        if (count === 0) {
            return
        }
        fillToast.field = field
        fillToast.target = target
        fillToast.text = Data.fill(Texts.t("ui.take.fill_offer"), [count])
        // A page pushed by url is made without a window (Kirigami): take the
        // window's overlay now, when the offer is shown.
        fillToast.parent = pane.QQC2.Overlay.overlay
        fillToast.show()
    }

    function hideToasts() {
        fillToast.hide()
        filledToast.hide()
    }

    // The fill, then what it did with the way back (QA Q4-06).
    function fill() {
        const filled = Vfx.fillFollowers(fillToast.target, fillToast.field)
        const count = (Data.parse(filled)?.takes ?? []).length
        if (count === 0) {
            return
        }
        filledToast.field = fillToast.field
        filledToast.filled = filled
        filledToast.text = Data.fill(Texts.t(count === 1 ? "ui.take.filled_one" : "ui.take.filled"), [count])
        filledToast.parent = fillToast.parent
        filledToast.show()
    }

    // How far above the window's bottom a toast stands: over the main buttons and the tabs, so
    // that a tap meant for those never meets it (QA Q4-06). The heights are given, so that a
    // binding follows: the tabs come back once the keyboard goes.
    function toastLift(overlay, paneHeight, barHeight) {
        if (!overlay) {
            return 0
        }

        return overlay.height - pane.mapToItem(overlay, 0, paneHeight).y + barHeight + KanteStyle.unit(8)
    }

    // A photo or a voice note (media.js) of the take shown, as by its button. The strip that shows
    // the running note, its end and a failure is the last of the fields: they stay scrolled to it.
    function capture(kind) {
        fieldsView.atEnd = true
        fieldsView.follow()
        if (kind === Media.VOICE) {
            strip.startVoice()
            return
        }
        strip.takePhoto()
    }

    // The page is opened for another day: from the top again, and without the field typed in
    // last, which would take the focus back and scroll to itself.
    function toTop() {
        pane.focus = true
        fieldsView.atEnd = false
        fieldsView.contentY = 0
    }

    // ‹ and ›, the strip: shows another take of the day.
    function openTake(id) {
        if (!id) {
            return
        }
        pane.Window.window.timing?.begin("take:browse")
        pane.start.change(() => {
            pane.start.takeId = id
        })
    }

    // The take number typed in the dialog: the slate with that number.
    function renumber(text) {
        const number = parseInt(text, 10)
        if (!(number >= 1)) {
            return
        }
        const s = pane.view.slate
        Vfx.setSlate(pane.view.id, s.picture, s.setup, number)
    }

    function nextTake() {
        pane.Window.window.timing?.begin("take:next")
        pane.start.change(() => {
            const id = Vfx.nextTake(pane.takeId)
            if (id !== "") {
                pane.start.takeId = id
            }
        })
    }

    KeyboardSpace {
        id: keyboard

        target: pane
        flickable: fieldsView
    }

    // A tap on anything that is not typed in ends the typing, so the keyboard goes.
    TapHandler {
        onTapped: point => {
            const typing = pane.Window.activeFocusItem
            if (!typing) {
                return
            }
            const at = typing.mapFromItem(pane, point.position.x, point.position.y)
            const inside = at.x >= 0 && at.y >= 0 && at.x <= typing.width && at.y <= typing.height
            const onBar = chips.visible && point.position.y >= chips.y
                && point.position.y <= chips.y + chips.height
            if (!inside && !onBar) {
                pane.forceActiveFocus()
            }
        }
    }

    FieldsModel { id: checks }
    FieldsModel { id: lens }
    FieldsModel { id: choices }
    FieldsModel { id: numbers }
    FieldsModel { id: texts }
    FieldsModel { id: setupFields }
    FieldsModel { id: shotField }
    FieldsModel { id: splatField }

    NameDialog {
        id: slateDialog

        label: Texts.t("ui.slate.picture")
        allowed: "picture"
        onChosen: name => {
            const s = pane.view.slate
            Vfx.setSlate(pane.view.id, name, s.setup, s.take)
        }
    }
    TimeDialog {
        id: timeDialog

        row: ({ label: Texts.t("ui.time"), value: pane.view ? pane.view.time : null })
        owner: pane.view ? pane.view.id : ""
        onChanged: (value, owner) => {
            if (value) {
                Vfx.setTime(owner, value)
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.bottomMargin: keyboard.height
        spacing: 0
        visible: pane.view !== null

        // The slate (LF-10): picture and setup tap to edit, the take number opens a dialog, ‹ and › browse the day's takes.
        Rectangle {
            Layout.fillWidth: true
            Layout.maximumWidth: pane.width
            implicitHeight: slate.implicitHeight + KanteStyle.unit(4)
            color: KanteStyle.sunkenColor
            clip: true

            KanteCard {
                id: slate

                anchors.fill: parent
                anchors.margins: KanteStyle.unit(2)
                barColor: KanteStyle.warningColor
                implicitHeight: slateRow.implicitHeight + KanteStyle.unit(8)

                RowLayout {
                    id: slateRow

                    anchors.fill: parent
                    anchors.topMargin: KanteStyle.unit(4)
                    anchors.bottomMargin: KanteStyle.unit(4)
                    anchors.leftMargin: KanteStyle.unit(16)
                    anchors.rightMargin: KanteStyle.unit(8)
                    spacing: KanteStyle.unit(4)

                    component Figure: ColumnLayout {
                        property string label: ""
                        property string value: ""
                        property bool tappable: false
                        signal tapped()

                        Layout.fillWidth: true
                        Layout.preferredWidth: 1
                        Layout.minimumWidth: KanteStyle.unit(40)
                        spacing: 0

                        Text {
                            Layout.alignment: Qt.AlignHCenter
                            text: parent.label
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.labelFont()
                        }
                        Text {
                            Layout.alignment: Qt.AlignHCenter
                            text: parent.value
                            color: KanteStyle.strongTextColor
                            font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 2)

                            TapHandler { onTapped: parent.parent.tapped() }
                        }
                    }

                    Figure {
                        label: Texts.t("ui.slate.picture")
                        value: pane.view ? pane.view.slate.picture : ""
                        onTapped: {
                            slateDialog.name = pane.view.slate.picture
                            slateDialog.open()
                        }
                    }
                    Figure {
                        label: Texts.t("ui.slate.setup")
                        value: pane.view ? pane.view.slate.setup : ""
                        onTapped: setupDialog.openWith(pane.view.slate.setup)
                    }
                    ColumnLayout {
                        Layout.fillWidth: false
                        spacing: 0

                        Text {
                            Layout.alignment: Qt.AlignHCenter
                            text: Texts.t("ui.slate.take")
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.labelFont()
                        }
                        RowLayout {
                            Layout.alignment: Qt.AlignHCenter
                            spacing: KanteStyle.unit(2)

                            CutButton {
                                implicitWidth: KanteStyle.unit(48)
                                implicitHeight: KanteStyle.unit(48)
                                color: KanteStyle.tint1Color
                                accessibleName: Texts.t("ui.take.down")
                                objectName: "takePrevious"
                                tappable: pane.view !== null && pane.view.previous !== null
                                onClicked: pane.openTake(pane.view.previous)

                                Text {
                                    anchors.centerIn: parent
                                    opacity: parent.tappable ? 1 : 0.4
                                    text: "‹"
                                    color: parent.tappable ? KanteStyle.focusColor : KanteStyle.textColor
                                    font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 2)
                                }
                            }
                            Text {
                                objectName: "takeNumber"
                                // A tap renumbers: 48 dp like the arrows (NF-04).
                                Layout.minimumWidth: KanteStyle.unit(48)
                                Layout.minimumHeight: KanteStyle.unit(48)
                                verticalAlignment: Text.AlignVCenter
                                horizontalAlignment: Text.AlignHCenter
                                text: pane.view ? pane.view.slate.take : ""
                                color: KanteStyle.warningColor
                                font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 2)
                                Accessible.role: Accessible.Button
                                Accessible.name: Texts.t("ui.take.number")

                                TapHandler {
                                    onTapped: {
                                        numberDialog.name = String(pane.view.slate.take)
                                        numberDialog.open()
                                    }
                                }
                            }
                            CutButton {
                                implicitWidth: KanteStyle.unit(48)
                                implicitHeight: KanteStyle.unit(48)
                                color: KanteStyle.tint1Color
                                accessibleName: Texts.t("ui.take.up")
                                objectName: "takeNext"
                                tappable: pane.view !== null && pane.view.next !== null
                                onClicked: pane.openTake(pane.view.next)

                                Text {
                                    anchors.centerIn: parent
                                    opacity: parent.tappable ? 1 : 0.4
                                    text: "›"
                                    color: parent.tappable ? KanteStyle.focusColor : KanteStyle.textColor
                                    font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 2)
                                }
                            }
                        }
                    }
                }
            }
        }

        // An earlier take looks like the current one: the strip says so and leads to the last.
        CutButton {
            objectName: "earlierStrip"
            visible: pane.view !== null && pane.view.last !== null && !pane.start.typing
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(12)
            Layout.rightMargin: KanteStyle.unit(12)
            Layout.topMargin: KanteStyle.unit(4)
            implicitHeight: KanteStyle.unit(48)
            color: KanteStyle.tint1Color
            edge: KanteStyle.warningColor
            accessibleName: Texts.t("ui.take.earlier")
            onClicked: pane.openTake(pane.view.last)

            Text {
                anchors.centerIn: parent
                text: Texts.t("ui.take.earlier")
                color: KanteStyle.warningColor
                font: KanteStyle.labelFont()
            }
        }

        // The time, what the take is like, what changed (LF-12, LF-13).
        RowLayout {
            objectName: "takeHead"
            visible: !pane.start.typing
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(12)
            Layout.rightMargin: KanteStyle.unit(12)
            spacing: KanteStyle.unit(8)

            // The take's time with its date: a tap opens the dialog to change it (48 dp, NF-04).
            CutButton {
                implicitHeight: KanteStyle.unit(48)
                implicitWidth: timeText.implicitWidth + KanteStyle.unit(20)
                color: KanteStyle.tint1Color
                accessibleName: Texts.t("ui.time")
                onClicked: timeDialog.open()

                Text {
                    id: timeText

                    anchors.centerIn: parent
                    text: pane.view ? pane.view.time_text : ""
                    color: KanteStyle.focusColor
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
                }
            }
            Text {
                objectName: "takeLike"
                Layout.fillWidth: true
                elide: Text.ElideRight
                // "Wie Take 4", or "Wie 12/1 T4" from another picture or setup: as the session words it.
                text: pane.view && pane.view.previous
                    ? pane.view.like
                    : Texts.t("ui.take.first")
                color: KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
            }
            Text {
                visible: pane.view !== null && pane.view.previous !== null
                text: pane.changedCount === 0
                    ? Texts.t("ui.take.unchanged")
                    : Texts.t("ui.take.changed").replace("%1", pane.changedCount)
                color: KanteStyle.focusColor
                font: KanteStyle.labelFont()
            }
        }
        WhoLine {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(12)
            Layout.rightMargin: KanteStyle.unit(12)
            line: pane.view && !pane.start.typing ? pane.view.changed_by ?? "" : ""
        }
        // The day was closed and the data changed since (LF-76): said where the change is made.
        Text {
            objectName: "closedChanged"
            readonly property var close: pane.start.day ? pane.start.day.close : null

            visible: close !== null && close.state === "changed" && !pane.start.typing
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(12)
            Layout.rightMargin: KanteStyle.unit(12)
            elide: Text.ElideRight
            text: close ? close.text : ""
            color: KanteStyle.warningColor
            font: KanteStyle.smallFont
        }
        // The fields scroll under this edge (QA Q4-15).
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 1
            color: fieldsView.contentY > 0 ? KanteStyle.frameColor : "transparent"
        }

        // The fields: a take fits one screen with the standard template (LF-15); more scrolls.
        Flickable {
            id: fieldsView

            objectName: "takeFields"
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            contentHeight: body.implicitHeight + KanteStyle.unit(8)
            boundsBehavior: Flickable.StopAtBounds
            flickableDirection: Flickable.VerticalFlick

            // Kept at the end while the content grows (a message), until the person scrolls or types.
            property bool atEnd: false

            function follow() {
                if (fieldsView.atEnd) {
                    fieldsView.contentY = Math.max(0, fieldsView.contentHeight - fieldsView.height)
                }
            }
            onContentHeightChanged: Qt.callLater(fieldsView.follow)
            onHeightChanged: Qt.callLater(fieldsView.follow)
            onMovementStarted: fieldsView.atEnd = false
            Connections {
                target: keyboard
                function onFocusItemChanged() {
                    if (keyboard.focusItem?.cursorPosition !== undefined) {
                        fieldsView.atEnd = false
                    }
                }
            }

            ColumnLayout {
                id: body

                x: KanteStyle.unit(12)
                width: parent.width - 2 * KanteStyle.unit(12)
                spacing: KanteStyle.unit(4)

                Repeater {
                    model: pane.view ? pane.view.warnings : []

                    KanteCallout {
                        required property string modelData

                        Layout.fillWidth: true
                        kind: KanteCallout.Kind.Warn
                        autoHide: false
                        text: modelData
                    }
                }
                Text {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    objectName: "signs"
                    text: pane.carries ? Texts.t("ui.take.legend") + " · " + Texts.t("ui.take.legend_carried") : Texts.t("ui.take.legend")
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.labelFont()
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: checks
                    entityKind: "take"
                    onSaved: (field, target) => pane.offerFill(field, target)
                    entityId: pane.takeId
                    columns: 3
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: lens
                    entityKind: "take"
                    onSaved: (field, target) => pane.offerFill(field, target)
                    entityId: pane.takeId
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: choices
                    entityKind: "take"
                    onSaved: (field, target) => pane.offerFill(field, target)
                    entityId: pane.takeId
                }
                // The scan the take belongs to (LF-17); "no scan" is the empty value.
                FieldList {
                    Layout.fillWidth: true
                    fields: splatField
                    // A choice commits at once, so the shown take is the one meant.
                    onEdited: (field, value) => Vfx.setTakeSplat(pane.takeId, value ?? "")
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: numbers
                    entityKind: "take"
                    onSaved: (field, target) => pane.offerFill(field, target)
                    entityId: pane.takeId
                    columns: 3
                    onSuggesting: (row, cell, focused) => chips.follow(row, cell, focused)
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: texts
                    entityKind: "take"
                    onSaved: (field, target) => pane.offerFill(field, target)
                    entityId: pane.takeId
                    columns: 2
                    onSuggesting: (row, cell, focused) => chips.follow(row, cell, focused)
                }
                // The answers of the take's setup (HDRI), editable here too.
                FieldList {
                    Layout.fillWidth: true
                    fields: setupFields
                    entityKind: "setup"
                    entityId: pane.view && pane.view.setup_id ? pane.view.setup_id : ""
                    onSuggesting: (row, cell, focused) => chips.follow(row, cell, focused)
                }
                // The shot of the setup (LF-73), the same for every take of it.
                FieldList {
                    Layout.fillWidth: true
                    fields: shotField
                    owner: pane.takeId
                    onEdited: (field, value, owner) => Vfx.setShot(owner, value)
                    onSuggesting: (row, cell, focused) => chips.follow(row, cell, focused)
                }
                // Photos and voice notes (LF-79), at the end: nothing between the fields and the
                // main buttons.
                MediaStrip {
                    id: strip

                    Layout.fillWidth: true
                    Layout.topMargin: KanteStyle.unit(4)
                    owner: pane.takeId
                    ownerName: pane.view?.slate.label ?? ""
                    media: pane.view ? pane.view.media : []
                    voice: true
                    above: mainBar
                }
            }
        }

        // The presets of the field being typed in sit right above the keyboard (LF-46).
        SuggestionBar {
            id: chips

            Layout.fillWidth: true
        }

        // The main actions at the bottom, within reach of one thumb (NF-04, NF-05).
        BottomBar {
            id: mainBar

            objectName: "mainBar"
            Layout.fillWidth: true

            KanteButton {
                Layout.preferredWidth: parent.width * 0.54
                Layout.preferredHeight: KanteStyle.unit(56)
                text: Texts.t("ui.setup.new")
                onClicked: {
                    pane.Window.window.timing?.begin("setup:new")
                    pane.sheetOpen = true
                }
            }
            KanteButton {
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(56)
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                text: Texts.t("ui.take.next")
                onClicked: pane.nextTake()
            }
        }
    }

    // A day without a take: only the way to the first.
    KanteEmptyState {
        visible: pane.view === null && !pane.sheetOpen
        anchors.fill: parent
        title: Texts.t("ui.take.none")
        text: Texts.t("ui.take.none_hint")

        KanteButton {
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Primary
            text: Texts.t("ui.setup.new")
            onClicked: pane.sheetOpen = true
        }
    }

    // Made at its first opening, not with the page (NF-08).
    Loader {
        anchors.fill: parent
        active: pane.sheetMade

        sourceComponent: NewSetupSheet {
            anchors.fill: parent
            start: pane.start
            takeId: pane.takeId
            open: pane.sheetOpen
            onClosed: pane.sheetOpen = false
            // Its first take starts at the top: there is what changed.
            onMade: pane.toTop()
        }
    }

    NameDialog {
        id: numberDialog

        objectName: "numberDialog"

        label: Texts.t("ui.take.number")
        allowed: "digits"
        onChosen: name => pane.renumber(name)
    }
    NameDialog {
        id: setupDialog

        function openWith(setup) {
            setupDialog.name = setup
            setupDialog.open()
        }

        label: Texts.t("ui.slate.setup")
        allowed: "digits"
        onChosen: name => {
            const s = pane.view.slate
            Vfx.setSlate(pane.view.id, s.picture, name, s.take)
        }
    }

    // The toast lives in the window's overlay: it goes with the page it belongs to.
    Connections {
        target: pane.Window.window ? pane.Window.window.pageStack : null
        function onPageRemoved(page) {
            if (Data.within(pane, page)) {
                pane.hideToasts()
            }
        }
    }

    // "Auch in 2 folgende Takes eintragen?" after a gap was filled in (QA Q3-05).
    // The toasts sit in the window's overlay once shown and in no page before: a toast slides
    // whenever its width changes, so among the pane's items it slid through the opening page.
    readonly property KanteToast fillOffer: KanteToast {
        id: fillToast

        property string field: ""
        property string target: ""

        anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
        anchors.bottom: parent ? parent.bottom : undefined
        anchors.bottomMargin: pane.toastLift(parent, pane.height, mainBar.height)
        width: parent ? Math.min(implicitWidth, parent.width - 2 * KanteStyle.unit(16)) : implicitWidth
        // As the undo toast: on set the hands are often busy.
        life: 10000
        actionText: Texts.t("ui.take.fill")
        onActionTriggered: pane.fill()
    }
    readonly property KanteToast fillNote: KanteToast {
        id: filledToast

        property string field: ""
        // What was filled, as `Vfx.fillFollowers` gave them.
        property string filled: ""

        objectName: "filledToast"
        anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
        anchors.bottom: parent ? parent.bottom : undefined
        anchors.bottomMargin: pane.toastLift(parent, pane.height, mainBar.height)
        width: parent ? Math.min(implicitWidth, parent.width - 2 * KanteStyle.unit(16)) : implicitWidth
        kind: KanteToast.Kind.Ok
        life: 10000
        actionText: Texts.t("ui.trash.undo")
        onActionTriggered: Vfx.unfill(filledToast.field, filledToast.filled)
    }
}
