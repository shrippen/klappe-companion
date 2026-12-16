import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// The splat screen (Entwurf D2): the splat's slate S<n>, room, light and time (button "jetzt"),
// the reminders as checks with big tap targets; a reminder not ticked is marked "fehlt" (LF-30,
// LF-31). The splats of the day are chips on top.
Item {
    id: pane

    required property var start
    property bool active: false
    readonly property alias mainButtons: mainBar
    property bool stale: true
    property var view: null
    readonly property string splatId: start.shownSplat

    function refreshIfStale() {
        if (!pane.stale || !pane.active) {
            return
        }
        pane.stale = false
        pane.load()
    }
    onActiveChanged: refreshIfStale()

    function load() {
        // From the start page itself: this pane's own `splatId` follows it a moment later.
        const id = pane.start.shownSplat
        pane.view = id !== "" ? Data.parse(Vfx.splatView(id)) : null
        reminders.update(pane.view ? pane.view.fields : [])
    }

    function addSplat() {
        pane.start.change(() => {
            const id = Vfx.addSplat(pane.start.shownDay)
            if (id !== "") {
                pane.start.splatId = id
            }
        })
    }

    FieldsModel { id: reminders }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0
        visible: pane.view !== null

        // The splats of the day: one tap to another.
        Flickable {
            visible: pane.start.day !== null && pane.start.day.splats.length > 1
            Layout.fillWidth: true
            implicitHeight: visible ? KanteStyle.unit(60) : 0
            contentWidth: chips.implicitWidth
            clip: true
            boundsBehavior: Flickable.StopAtBounds

            Row {
                id: chips

                x: KanteStyle.unit(12)
                spacing: KanteStyle.unit(6)
                topPadding: KanteStyle.unit(6)

                Repeater {
                    model: pane.start.day ? pane.start.day.splats : []

                    CutButton {
                        id: chip

                        required property var modelData
                        readonly property bool chosen: modelData.id === pane.splatId

                        implicitWidth: KanteStyle.unit(64)
                        implicitHeight: KanteStyle.unit(48)
                        color: chosen ? KanteStyle.primaryColor : KanteStyle.cardColor
                        edge: modelData.incomplete && !chosen ? KanteStyle.warningColor : "transparent"
                        accessibleName: modelData.label
                        onClicked: pane.start.splatId = modelData.id

                        Text {
                            anchors.centerIn: parent
                            text: chip.modelData.label
                            color: chip.chosen ? KanteStyle.primaryTextColor : KanteStyle.textColor
                            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
                        }
                    }
                }
            }
        }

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
                spacing: KanteStyle.unit(6)

                Repeater {
                    model: pane.view ? pane.view.warnings : []

                    KanteCallout {
                        required property string modelData

                        Layout.topMargin: KanteStyle.unit(6)
                        Layout.fillWidth: true
                        kind: KanteCallout.Kind.Warn
                        autoHide: false
                        text: modelData
                    }
                }

                // The splat's slate, and its time with its date ("jetzt" sets both).
                KanteCard {
                    Layout.topMargin: KanteStyle.unit(6)
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(54)
                    barColor: KanteStyle.focusColor

                    RowLayout {
                        anchors.fill: parent
                        anchors.margins: KanteStyle.unit(12)

                        Text {
                            text: Texts.t("ui.splat.one")
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.labelFont()
                        }
                        Text {
                            id: label

                            Layout.fillWidth: true
                            text: pane.view ? pane.view.label : ""
                            color: KanteStyle.focusColor
                            font: KanteStyle.titleFont(KanteStyle.defaultFont.pointSize * 1.8)
                        }
                    }
                }
                WhoLine {
                    Layout.fillWidth: true
                    line: pane.view ? pane.view.changed_by ?? "" : ""
                }
                TimeCell {
                    Layout.fillWidth: true
                    owner: pane.splatId
                    row: ({
                        label: Texts.t("ui.time"),
                        value: pane.view ? pane.view.time : null,
                        default_date: pane.view ? pane.view.default_date : ""
                    })
                    onCommit: (value, owner) => Vfx.setSplatTime(owner, value ?? "")
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(6)

                    TextCell {
                        Layout.fillWidth: true
                        owner: pane.splatId
                        row: ({
                            id: "room",
                            label: Texts.t("ui.splat.room"),
                            value: pane.view ? pane.view.room : "",
                            suggestions: (pane.view ? pane.view.room_suggestions : []).map(n => ({ value: n, text: n }))
                        })
                        onCommit: (value, owner) => Vfx.setSplatRoom(owner, value ?? "")
                        onFocusedChanged: presets.follow(row, this, focused)
                    }
                    TextCell {
                        Layout.fillWidth: true
                        owner: pane.splatId
                        row: ({ label: Texts.t("ui.splat.light"), value: pane.view ? pane.view.light : "" })
                        onCommit: (value, owner) => Vfx.setSplatLight(owner, value ?? "")
                    }
                }
                Text {
                    Layout.topMargin: KanteStyle.unit(4)
                    text: Texts.t("ui.splat.reminders")
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.labelFont()
                }
                FieldList {
                    Layout.fillWidth: true
                    fields: reminders
                    entityKind: "splat"
                    entityId: pane.splatId
                    big: true
                    onSuggesting: (row, cell, focused) => presets.follow(row, cell, focused)
                }
                // Photos (LF-79); a splat takes no voice note.
                MediaStrip {
                    Layout.fillWidth: true
                    Layout.topMargin: KanteStyle.unit(4)
                    owner: pane.splatId
                    ownerName: pane.view?.label ?? ""
                    media: pane.view ? pane.view.media : []
                    above: mainBar
                }
                HoldButton {
                    objectName: "splatDelete"
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(48)
                    Layout.topMargin: KanteStyle.unit(16)
                    what: Texts.t("ui.splat.delete")
                    onHeld: pane.start.askSplat()
                }
            }
        }

        // The presets of the field being typed in sit right above the keyboard (LF-46).
        SuggestionBar {
            id: presets

            Layout.fillWidth: true
        }

        BottomBar {
            id: mainBar

            objectName: "splatBar"
            Layout.fillWidth: true

            KanteButton {
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(56)
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                text: Texts.t("ui.splat.new")
                onClicked: pane.addSplat()
            }
        }
    }

    KanteEmptyState {
        visible: pane.view === null
        anchors.fill: parent
        title: Texts.t("ui.splat.none")
        text: Texts.t("ui.splat.none_hint")

        KanteButton {
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Primary
            text: Texts.t("ui.splat.new")
            onClicked: pane.addSplat()
        }
    }
}
