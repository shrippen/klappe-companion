import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"
import "../shell/data.js" as Data

// One kept picture of the monitor, the camera's beside the view, with its line:
// swiped to the next, a tap shows it in full.
ShellPage {
    id: page

    property string pictureId: ""
    // `Light.pictureView`.
    property var view: ({ name: "", time_text: "", said: "", picture: null })

    // The pictures kept, for the swipe; the measurements have their own page.
    property var siblings: []

    folder: "licht/"
    title: page.view.name
    onReload: page.read()
    onPictureIdChanged: page.read()

    function read() {
        if (page.pictureId === "") {
            return
        }
        page.view = Data.parse(Light.pictureView(page.pictureId)) ?? page.view
        const kept = (Data.parse(Light.homeView())?.items ?? []).filter(i => i.kind === "picture" && i.picture)
        page.siblings = kept.map(i => ({ id: i.id, file: i.picture, name: i.name + ", " + i.said }))
    }

    // Drawn before the first tap (PageCache); nothing to read yet.
    function warm() {}

    PictureViewer {
        id: viewer

        pictures: page.siblings
        current: page.pictureId
        note: hand.note
        onMoved: id => page.pictureId = id
        onShareAsked: hand.handOn()
    }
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

        PictureStrip {
            id: strip

            visible: page.view.picture !== null
            Layout.fillWidth: true
            pictures: page.siblings
            current: page.pictureId
            onMoved: id => page.pictureId = id
            onOpened: viewer.open()
        }
        Text {
            visible: page.view.picture === null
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
        ShareActions {
            id: hand

            objectName: "pictureShare"
            visible: page.view.picture !== null
            make: () => {
                strip.settle()
                return Data.parse(Light.share(page.pictureId)) ?? ""
            }
            fileName: Data.baseName(hand.target)
            mime: "image/jpeg"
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
