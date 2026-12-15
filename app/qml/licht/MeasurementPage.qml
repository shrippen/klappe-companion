import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"
import "../shell/data.js" as Data
import "stops.js" as Stops

// One kept measurement: the picture beside the wall's colours (before 15.12.2026 the photo with the
// colours over it), its numbers, the setup it was made with. A tap opens the picture large.
ShellPage {
    id: page

    property string measurementId: ""
    // `Light.measurementView`.
    property var view: page.blank()

    function blank() {
        return { name: "", time_text: "", stops: Stops.blank(), columns: Stops.COLUMNS, tolerance: 0, even: "", even_tier: "good",
            low: "", high: "", key: "", key_tier: "good", key_note: "", unsure_note: "", distance: "", distance_tier: "good", checks: [], pair: false }
    }

    folder: "licht/"
    title: page.view.name
    onReload: page.view = Data.parse(Light.measurementView(page.measurementId)) ?? page.blank()

    // The cells are made before the first tap (PageCache); nothing to read yet.
    function warm() {}

    NameDialog {
        id: rename

        label: Texts.t("ui.light.rename")
        onChosen: name => Light.rename(page.measurementId, name)
    }
    PictureViewer {
        id: viewer

        pictures: [{ id: page.measurementId, file: page.view.picture, name: page.view.name }]
        current: page.measurementId
        note: hand.note
        onShareAsked: hand.handOn()
    }
    ConfirmDialog {
        id: removeAsk

        question: Texts.t("ui.light.remove_ask")
        onAccepted: {
            page.gone = true
            if (Light.remove(page.measurementId)) {
                page.leave()
                return
            }
            page.gone = false
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        Image {
            objectName: "keptPair"
            visible: page.view.pair ?? false
            Layout.fillWidth: true
            Layout.preferredHeight: implicitWidth > 0 ? width * implicitHeight / implicitWidth : 0
            asynchronous: true
            fillMode: Image.PreserveAspectFit
            source: visible && page.view.picture ? "file://" + page.view.picture : ""
            Accessible.role: Accessible.Graphic
            Accessible.name: page.view.name + ", " + page.view.even + " " + Texts.t("ui.light.even")

            MouseArea {
                anchors.fill: parent
                onClicked: viewer.open()
            }
        }
        ShareActions {
            id: hand

            objectName: "measurementShare"
            visible: note !== ""
            buttons: false
            make: () => Data.parse(Light.share(page.measurementId)) ?? ""
            fileName: Data.baseName(hand.target)
            mime: "image/jpeg"
        }
        Rectangle {
            visible: !page.view.pair
            Layout.fillWidth: true
            Layout.preferredHeight: width / Stops.RATIO
            color: KanteStyle.stageColor

            Image {
                anchors.fill: parent
                asynchronous: true
                fillMode: Image.Stretch
                source: !page.view.pair && page.view.picture ? "file://" + page.view.picture : ""
            }
            Text {
                visible: !page.view.picture && views.currentIndex === 1
                anchors.centerIn: parent
                text: Texts.t("ui.light.no_picture")
                color: KanteStyle.stageTextColor
                font: KanteStyle.labelFont()
            }
            WallColor {
                objectName: "wallColor"
                anchors.fill: parent
                visible: views.currentIndex === 0
                values: page.view.stops
                columns: page.view.columns
                tolerance: page.view.tolerance
            }
        }
        RowLayout {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(16)

            KanteFalseColorScale {
                visible: !page.view.pair
                Layout.alignment: Qt.AlignTop
                labels: Stops.SCALE
                title: Texts.t("ui.light.stops")
            }
            ColumnLayout {
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                spacing: KanteStyle.unit(10)

                KanteSegmented {
                    id: views

                    visible: !page.view.pair
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(48)
                    model: [Texts.t("ui.light.view.color"), Texts.t("ui.light.view.picture")]
                    onActivated: index => views.currentIndex = index
                }
                WallValues {
                    Layout.fillWidth: true
                    view: page.view
                }
                Text {
                    visible: page.view.unsure_note !== ""
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    text: "! " + page.view.unsure_note
                    color: KanteStyle.warningColor
                    font: KanteStyle.defaultFont
                }
                Text {
                    visible: page.view.key_note !== ""
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    text: page.view.key_note
                    color: KanteStyle.textColor
                    font: KanteStyle.defaultFont
                }
            }
        }

        SectionCard {
            title: Texts.t("ui.light.setup")

            Text {
                Layout.fillWidth: true
                text: page.view.time_text
                color: KanteStyle.mutedTextColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            }
            Text {
                visible: page.view.distance !== ""
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: (page.view.distance_tier === "good" ? "✓ " : "! ") + Texts.t("ui.light.distance") + ": " + page.view.distance
                color: page.view.distance_tier === "good" ? KanteStyle.textColor : KanteStyle.warningColor
                font: KanteStyle.defaultFont
            }
            Repeater {
                model: page.view.checks

                Text {
                    required property var modelData

                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    text: (modelData.done ? "✓ " : "○ ") + modelData.name
                    color: modelData.done ? KanteStyle.textColor : KanteStyle.mutedTextColor
                    font: KanteStyle.defaultFont
                }
            }
        }
        RowLayout {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(8)

            KanteButton {
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                text: Texts.t("ui.light.rename")
                onClicked: {
                    rename.name = page.view.name
                    rename.open()
                }
            }
            KanteButton {
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                emphasis: KanteButton.Emphasis.Destructive
                text: Texts.t("ui.delete")
                onClicked: removeAsk.open()
            }
        }
    }
}
