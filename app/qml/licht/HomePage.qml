import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data

// The light module's first page: the greenscreen being set up (distance, grey card, checks) and
// the measurements kept. "Wand messen" in the thumb bar opens the meter, "Sucher" the viewfinder.
ShellPage {
    id: page

    // `Light.homeView`.
    property var view: ({ distance: "", distance_note: "", card: "", checks: [], done: 0, items: [] })

    folder: "licht/"
    title: Texts.t("ui.light.title")
    onReload: page.read()

    // Draws the page once before it is opened (PageCache).
    function warm() {
        page.read()
    }

    function read() {
        page.view = Data.parse(Light.homeView()) ?? page.view
        luts.read()
    }

    // The camera starts with the tap, its permission is asked there.
    function measure() {
        distance.save()
        FixedCamera.open()
        page.push("MeasurePage", {})
    }

    // The same for the viewfinder's camera.
    function find() {
        distance.save()
        Capture.openFinder()
        page.push("ViewfinderPage", {})
    }

    footer: KanteThumbBar {
        objectName: "lightBar"
        startAction: Capture.canCapture ? finder : null
        mainAction: QQC2.Action {
            text: Texts.t("ui.light.measure")
            enabled: FixedCamera.available
            onTriggered: page.measure()
        }
    }

    QQC2.Action {
        id: finder

        text: Texts.t("ui.light.finder")
        onTriggered: page.find()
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

            Repeater {
                model: page.view.checks

                CutButton {
                    id: check

                    required property var modelData

                    objectName: "lightCheck"
                    Layout.fillWidth: true
                    color: modelData.done ? KanteStyle.tint2Color : KanteStyle.cardColor
                    accessibleName: modelData.name
                    Accessible.checkable: true
                    Accessible.checked: modelData.done
                    onClicked: Light.toggleCheck(check.modelData.id)

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: KanteStyle.unit(12)
                        anchors.rightMargin: KanteStyle.unit(12)
                        spacing: KanteStyle.unit(10)

                        Text {
                            text: check.modelData.done ? "✓" : "○"
                            color: check.modelData.done ? KanteStyle.accentColor : KanteStyle.mutedTextColor
                            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize * 1.3, true)
                        }
                        Text {
                            Layout.fillWidth: true
                            text: check.modelData.name
                            wrapMode: Text.Wrap
                            maximumLineCount: 2
                            elide: Text.ElideRight
                            color: KanteStyle.textColor
                            font: KanteStyle.defaultFont
                        }
                    }
                }
            }
            KanteButton {
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                text: Texts.t("ui.light.next")
                onClicked: nextAsk.open()
            }
        }

        LutSection {
            id: luts

            Layout.fillWidth: true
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
                readonly property bool good: modelData.tier === "good"

                objectName: "lightItem"
                Layout.fillWidth: true
                implicitHeight: KanteStyle.unit(56)
                accessibleName: modelData.name + ", " + modelData.even + " " + Texts.t("ui.light.even")
                onClicked: page.push("MeasurementPage", { measurementId: item.modelData.id })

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
                        text: (item.good ? "✓ " : "! ") + item.modelData.even
                        color: item.good ? KanteStyle.positiveTextColor : KanteStyle.warningColor
                        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
                    }
                }
            }
        }
    }
}
