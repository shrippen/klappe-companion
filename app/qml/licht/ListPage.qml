import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data

// What the monitor kept, opened from its camera page: the pictures and measurements, below them the
// greenscreen being set up (distance, grey card, checks). Back goes to the camera, or
// to the start page when its thumb bar opened it (`direct`).
ShellPage {
    id: page

    // `Light.homeView`.
    property var view: ({ distance: "", distance_note: "", card: "", checks: [], done: 0, items: [] })

    // Opened from the start page's thumb bar: back goes there, not to the camera.
    property bool direct: false
    onOpenedChanged: {
        if (!page.opened) {
            page.direct = false
        }
    }

    folder: "licht/"
    title: Texts.t("ui.light.title")
    onReload: page.read()

    // Draws the page once before it is opened (PageCache).
    function warm() {
        page.read()
    }

    function read() {
        page.view = Data.parse(Light.homeView()) ?? page.view
    }

    function toCamera() {
        distance.save()
        page.swap("MeasurePage", {})
    }

    function back() {
        if (!page.direct) {
            page.toCamera()
            return
        }
        distance.save()
        page.close()
    }

    // The system's back too.
    onBackRequested: event => {
        event.accepted = true
        page.back()
    }

    footer: KanteThumbBar {
        objectName: "lightBar"
        mainAction: QQC2.Action {
            text: Texts.t("ui.light.measure")
            enabled: FixedCamera.available
            onTriggered: page.toCamera()
        }
    }

    ConfirmDialog {
        id: nextAsk

        heading: Texts.t("ui.light.next")
        question: Texts.t("ui.light.next_ask")
        onAccepted: Light.nextSetup()
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        Text {
            visible: !FixedCamera.available
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.light.no_camera")
            color: KanteStyle.warningColor
            font: KanteStyle.defaultFont
        }

        KanteSectionLabel {
            Layout.fillWidth: true
            text: Texts.t("ui.light.kept")
            rule: true
        }
        Text {
            visible: page.view.items.length === 0
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.light.kept_none")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
        }
        Repeater {
            model: page.view.items

            CutButton {
                id: item

                required property var modelData
                readonly property bool wall: modelData.kind === "wall"
                readonly property bool good: modelData.tier === "good"

                objectName: "lightItem"
                Layout.fillWidth: true
                implicitHeight: KanteStyle.unit(56)
                accessibleName: modelData.name + ", " + modelData.said + (item.wall ? " " + Texts.t("ui.light.even") : "")
                onClicked: item.wall ? page.push("MeasurementPage", { measurementId: item.modelData.id })
                                     : page.push("PicturePage", { pictureId: item.modelData.id })

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: KanteStyle.unit(14)
                    anchors.rightMargin: KanteStyle.unit(14)
                    spacing: KanteStyle.unit(8)

                    Text {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        text: item.modelData.name
                        color: KanteStyle.strongTextColor
                        font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
                    }
                    Text {
                        text: item.modelData.time_text
                        color: KanteStyle.mutedTextColor
                        font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
                    }
                    Text {
                        Layout.maximumWidth: item.width / 2
                        elide: Text.ElideRight
                        text: (!item.wall ? "" : item.good ? "✓ " : "! ") + item.modelData.said
                        color: !item.wall ? KanteStyle.textColor : item.good ? KanteStyle.positiveTextColor : KanteStyle.warningColor
                        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
                    }
                }
            }
        }
        SectionCard {
            title: Texts.t("ui.light.setup")

            RowLayout {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(8)

                Text {
                    Layout.fillWidth: true
                    text: Texts.t("ui.light.distance")
                    wrapMode: Text.Wrap
                    color: KanteStyle.textColor
                    font: KanteStyle.defaultFont
                }
                KanteTextField {
                    id: distance

                    objectName: "distanceField"

                    // Typed since the last save: focus in and out is no input.
                    property bool typed: false

                    function save() {
                        typing.settle()
                        if (!distance.typed) {
                            return
                        }
                        distance.invalid = Data.toNumber(distance.text) === undefined
                        if (distance.invalid) {
                            return
                        }
                        distance.typed = false
                        Light.setDistance(distance.text)
                    }

                    Layout.preferredWidth: KanteStyle.unit(80)
                    Layout.preferredHeight: KanteStyle.unit(48)
                    horizontalAlignment: TextInput.AlignRight
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                    inputMethodHints: Qt.ImhFormattedNumbersOnly
                    EnterKey.type: Qt.EnterKeyDone
                    Accessible.name: Texts.t("ui.light.distance")
                    Binding on text {
                        when: !distance.activeFocus
                        value: page.view.distance
                        restoreMode: Binding.RestoreNone
                    }
                    onTextEdited: {
                        distance.typed = true
                        typing.typed()
                    }
                    onEditingFinished: distance.save()
                    onAccepted: {
                        distance.focus = false
                        Qt.inputMethod.hide()
                    }

                    // NF-02: kept soon after the last key; half a number ("2,") waits for more.
                    SaveWhileTyping {
                        id: typing

                        onDue: {
                            if (Data.toNumber(distance.text) > 0) {
                                distance.save()
                            }
                        }
                    }
                }
                Text {
                    text: Texts.t("ui.light.metres")
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                }
            }
            Text {
                visible: page.view.distance_note !== ""
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: "! " + page.view.distance_note
                color: KanteStyle.warningColor
                font: KanteStyle.defaultFont
            }
            Text {
                objectName: "cardLine"
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: page.view.card !== "" ? "✓ " + page.view.card : Texts.t("ui.light.no_card")
                color: page.view.card !== "" ? KanteStyle.positiveTextColor : KanteStyle.mutedTextColor
                font: KanteStyle.defaultFont
            }
        }

        SectionCard {
            section: ({ title: Texts.t("ui.light.checks"), done: page.view.done, total: page.view.checks.length,
                complete: page.view.checks.length > 0 && page.view.done === page.view.checks.length })

            CheckList {
                Layout.fillWidth: true
                checks: page.view.checks
                onTurned: id => Light.toggleCheck(id)
            }
            KanteButton {
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                text: Texts.t("ui.light.next")
                onClicked: nextAsk.open()
            }
        }
    }
}
