import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data

// One kept picture of the monitor, the camera's beside the view, with its line. A tap opens it large.
ShellPage {
    id: page

    property string pictureId: ""
    // `Light.pictureView`.
    property var view: ({ name: "", time_text: "", said: "", picture: null })

    folder: "licht/"
    title: page.view.name
    onReload: page.view = Data.parse(Light.pictureView(page.pictureId)) ?? page.view

    // Drawn before the first tap (PageCache); nothing to read yet.
    function warm() {}

    NameDialog {
        id: rename

        label: Texts.t("ui.light.rename")
        onChosen: name => Light.rename(page.pictureId, name)
    }
    ConfirmDialog {
        id: removeAsk

        question: Texts.t("ui.light.remove_picture_ask")
        onAccepted: {
            page.gone = true
            if (Light.remove(page.pictureId)) {
                page.leave()
                return
            }
            page.gone = false
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        Image {
            id: still

            objectName: "keptPicture"
            visible: source.toString() !== ""
            Layout.fillWidth: true
            Layout.preferredHeight: implicitWidth > 0 ? width * implicitHeight / implicitWidth : 0
            asynchronous: true
            fillMode: Image.PreserveAspectFit
            source: page.view.picture ? "file://" + page.view.picture : ""
            Accessible.role: Accessible.Graphic
            Accessible.name: page.view.name + ", " + page.view.said

            MouseArea {
                anchors.fill: parent
                onClicked: Platform.open(page.view.picture, "image/jpeg")
            }
        }
        Text {
            visible: !still.visible
            Layout.fillWidth: true
            text: Texts.t("ui.light.no_picture")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
        }
        Text {
            objectName: "pictureSaid"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: page.view.said
            color: KanteStyle.textColor
            font: KanteStyle.defaultFont
        }
        Text {
            Layout.fillWidth: true
            text: page.view.time_text
            color: KanteStyle.mutedTextColor
            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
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
                objectName: "removePicture"
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                emphasis: KanteButton.Emphasis.Destructive
                text: Texts.t("ui.delete")
                onClicked: removeAsk.open()
            }
        }
    }
}
