import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// The take screen (Entwurf A2): the slate on top, the template's fields below, grouped by how
// they are entered (checks and yes/no, lens, choice, numbers, texts and times), "Neue
// Einstellung" and "Nächster Take" at the bottom. One screen for every take: the next take is
// a command and a new read of the view, not a new page (NF-08).
Item {
    id: pane

    required property var start
    property bool active: false
    property bool stale: true
    property bool sheetOpen: false
    // The shown take's view, null when the day has none.
    property var view: null
    readonly property string takeId: start.shownTake
    readonly property int changedCount: countChanged()

    // How a field is entered decides its group; the order inside a group is the template's.
    readonly property var groupOf: ({
        "check": 0, "yes_no": 0, "lens": 1, "filter": 1, "choice": 2, "number": 3, "text": 4, "time": 4
    })
    readonly property var groups: [checks, lens, choices, numbers, texts]

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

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
        for (let g = 0; g < pane.groups.length; ++g) {
            pane.groups[g].update(rows.filter(r => pane.groupOf[r.kind.name] === g))
        }
        setupFields.update(next ? next.setup_fields : [])
    }

    function countChanged() {
        if (!pane.view) {
            return 0
        }
        return pane.view.fields.filter(f => f.changed).length
    }

    // The take number of the take before, for "Wie Take 2".
    function previousNumber() {
        const takes = pane.start.day ? pane.start.day.takes : []
        const before = takes.find(t => pane.view && t.id === pane.view.previous)
        return before ? before.slate.take : 0
    }

    // Take −/+: the slate with another take number.
    function stepTake(by) {
        const s = pane.view.slate
        Vfx.setSlate(pane.view.id, s.picture, s.setup, s.take + by)
    }

    function nextTake() {
        pane.start.change(() => {
            const id = Vfx.nextTake(pane.takeId)
            if (id !== "") {
                pane.start.takeId = id
            }
        })
    }

    FieldsModel { id: checks }
    FieldsModel { id: lens }
    FieldsModel { id: choices }
    FieldsModel { id: numbers }
    FieldsModel { id: texts }
    FieldsModel { id: setupFields }

    NameDialog {
        id: slateDialog

        label: pane.tr("ui.slate.picture")
        onChosen: name => {
            const s = pane.view.slate
            Vfx.setSlate(pane.view.id, name, s.setup, s.take)
        }
    }
    TimeDialog {
        id: timeDialog

        row: ({ label: pane.tr("ui.time"), value: pane.view ? pane.view.time : null })
        owner: pane.view ? pane.view.id : ""
        onChanged: (value, owner) => {
            if (value) {
                Vfx.setTime(owner, value)
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0
        visible: pane.view !== null

        // The slate (LF-10): picture and setup tap to edit, the take steps with − and +.
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: slate.implicitHeight + KanteStyle.unit(4)
            color: KanteStyle.sunkenColor

            KanteCard {
                id: slate

                anchors.fill: parent
                anchors.margins: KanteStyle.unit(2)
                barColor: KanteStyle.warningColor
                implicitHeight: slateRow.implicitHeight + KanteStyle.unit(8)

                RowLayout {
                    id: slateRow

                    anchors.fill: parent
                    anchors.margins: KanteStyle.unit(4)
                    spacing: KanteStyle.unit(4)

                    component Figure: ColumnLayout {
                        property string label: ""
                        property string value: ""
                        property bool tappable: false
                        signal tapped()

                        Layout.fillWidth: true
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
                        label: pane.tr("ui.slate.picture")
                        value: pane.view ? pane.view.slate.picture : ""
                        onTapped: {
                            slateDialog.name = pane.view.slate.picture
                            slateDialog.open()
                        }
                    }
                    Figure {
                        label: pane.tr("ui.slate.setup")
                        value: pane.view ? pane.view.slate.setup : ""
                        onTapped: setupDialog.openWith(pane.view.slate.setup)
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Text {
                            Layout.alignment: Qt.AlignHCenter
                            text: pane.tr("ui.slate.take")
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
                                accessibleName: pane.tr("ui.take.down")
                                tappable: pane.view !== null && pane.view.slate.take > 1
                                onClicked: pane.stepTake(-1)

                                Text {
                                    anchors.centerIn: parent
                                    text: "−"
                                    color: KanteStyle.textColor
                                    font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 1.4)
                                }
                            }
                            Text {
                                Layout.minimumWidth: KanteStyle.unit(28)
                                horizontalAlignment: Text.AlignHCenter
                                text: pane.view ? pane.view.slate.take : ""
                                color: KanteStyle.warningColor
                                font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 2)
                            }
                            CutButton {
                                implicitWidth: KanteStyle.unit(48)
                                implicitHeight: KanteStyle.unit(48)
                                color: KanteStyle.tint1Color
                                accessibleName: pane.tr("ui.take.up")
                                onClicked: pane.stepTake(1)

                                Text {
                                    anchors.centerIn: parent
                                    text: "+"
                                    color: KanteStyle.textColor
                                    font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 1.4)
                                }
                            }
                        }
                    }
                }
            }
        }

        // The time, what the take is like, what changed (LF-12, LF-13).
        RowLayout {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(12)
            Layout.rightMargin: KanteStyle.unit(12)
            spacing: KanteStyle.unit(8)

            // The take's time with its date: a tap opens the dialog to change it (48 dp, NF-04).
            CutButton {
                implicitHeight: KanteStyle.unit(48)
                implicitWidth: timeText.implicitWidth + KanteStyle.unit(20)
                color: KanteStyle.tint1Color
                accessibleName: pane.tr("ui.time")
                onClicked: timeDialog.open()

                Text {
                    id: timeText

                    anchors.centerIn: parent
                    text: pane.view
                        ? Data.dayMonth(Data.dateOf(pane.view.time), pane.tr("ui.date.day_month")) + " " + Data.clock(pane.view.time)
                        : ""
                    color: KanteStyle.focusColor
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
                }
            }
            Text {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: pane.view && pane.view.previous
                    ? pane.tr("ui.take.like").replace("%1", pane.previousNumber())
                    : pane.tr("ui.take.first")
                color: KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
            }
            Text {
                visible: pane.view !== null && pane.view.previous !== null
                text: pane.changedCount === 0
                    ? pane.tr("ui.take.unchanged")
                    : pane.tr("ui.take.changed").replace("%1", pane.changedCount)
                color: KanteStyle.focusColor
                font: KanteStyle.labelFont()
            }
        }

        // The fields: a take fits one screen with the standard template (LF-15); more scrolls.
        Flickable {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            contentHeight: body.implicitHeight + KanteStyle.unit(8)
            boundsBehavior: Flickable.StopAtBounds
            flickableDirection: Flickable.VerticalFlick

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
                FieldList {
                    Layout.fillWidth: true
                    fields: checks
                    entityKind: "take"
                    entityId: pane.takeId
                    columns: 3
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: lens
                    entityKind: "take"
                    entityId: pane.takeId
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: choices
                    entityKind: "take"
                    entityId: pane.takeId
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: numbers
                    entityKind: "take"
                    entityId: pane.takeId
                    columns: 3
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: texts
                    entityKind: "take"
                    entityId: pane.takeId
                                columns: 2
                }
                // The answers of the take's setup (HDRI), editable here too.
                FieldList {
                    Layout.fillWidth: true
                    fields: setupFields
                    entityKind: "setup"
                    entityId: pane.view && pane.view.setup_id ? pane.view.setup_id : ""
                }
            }
        }

        // The main actions at the bottom, within reach of one thumb (NF-04, NF-05).
        BottomBar {
            Layout.fillWidth: true

            KanteButton {
                Layout.preferredWidth: parent.width * 0.54
                Layout.preferredHeight: KanteStyle.unit(56)
                text: pane.tr("ui.setup.new")
                onClicked: pane.sheetOpen = true
            }
            KanteButton {
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(56)
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                text: pane.tr("ui.take.next")
                onClicked: pane.nextTake()
            }
        }
    }

    // A day without a take: only the way to the first.
    KanteEmptyState {
        visible: pane.view === null && !pane.sheetOpen
        anchors.fill: parent
        title: pane.tr("ui.take.none")
        text: pane.tr("ui.take.none_hint")

        KanteButton {
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Primary
            text: pane.tr("ui.setup.new")
            onClicked: pane.sheetOpen = true
        }
    }

    NewSetupSheet {
        id: sheet

        anchors.fill: parent
        start: pane.start
        takeId: pane.takeId
        open: pane.sheetOpen
        onClosed: pane.sheetOpen = false
    }

    NameDialog {
        id: setupDialog

        function openWith(setup) {
            setupDialog.name = setup
            setupDialog.open()
        }

        label: pane.tr("ui.slate.setup")
        onChosen: name => {
            const s = pane.view.slate
            Vfx.setSlate(pane.view.id, s.picture, name, s.take)
        }
    }
}
