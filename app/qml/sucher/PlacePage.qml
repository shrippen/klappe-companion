import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data

// The stills kept at one location ("" for none), newest first. "Sucher hier" opens the
// viewfinder at this location, "Teilen" hands them all on as a ZIP; a tap on a still opens it.
ShellPage {
    id: page

    property string place: ""
    property string placeName: ""
    property var stills: []

    folder: "sucher/"
    title: page.placeName
    onReload: page.read()
    onPlaceChanged: page.read()

    // Draws the page once before it is opened (PageCache).
    function warm() {
        page.read()
    }

    function read() {
        page.stills = Data.parse(Sucher.stills(page.place)) ?? []
    }

    footer: KanteThumbBar {
        objectName: "placeBar"
        mainAction: QQC2.Action {
            text: Texts.t("ui.sucher.open_here")
            enabled: Finder.available
            onTriggered: page.push("FinderPage", { place: page.place, placeName: page.placeName })
        }
        endAction: page.stills.length === 0 ? null : shareAll
    }

    QQC2.Action {
        id: shareAll

        text: Texts.t("ui.share")
        onTriggered: zip.handOn()
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        ShareActions {
            id: zip

            objectName: "placeShare"
            visible: note !== ""
            buttons: false
            make: () => Data.parse(Sucher.sharePlace(page.place)) ?? ""
            fileName: Data.baseName(zip.target)
            mime: "application/zip"
        }

        // Kept on another phone, the picture not fetched yet: the ZIP is made without it.
        Text {
            readonly property int count: page.stills.filter(s => s.file === "").length

            objectName: "placeToCome"
            visible: count > 0
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: "! " + Data.fill(Texts.t("ui.sucher.to_come"), [Texts.number(count)])
            color: KanteStyle.warningColor
            font: KanteStyle.defaultFont
        }
        Text {
            objectName: "placeEmpty"
            visible: page.stills.length === 0
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.sucher.none_here")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
        }
        PictureGrid {
            visible: page.stills.length > 0

            Repeater {
                model: page.stills

                PictureTile {
                    required property var modelData

                    objectName: "placeStill"
                    Layout.fillWidth: true
                    file: modelData.file
                    name: modelData.name !== "" ? modelData.name : modelData.time
                    figure: modelData.focal
                    onClicked: page.push("StillPage", { stillId: modelData.id })
                }
            }
        }
    }
}
