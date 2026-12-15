import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data

// The stills kept at one location ("" for none), newest first. "Sucher hier" opens the
// viewfinder at this location; a tap on a still opens it.
ShellPage {
    id: page

    property string place: ""
    property string placeName: ""
    property var stills: []
    // Pictures are decoded this wide, enough for the list.
    readonly property int thumbPixels: 720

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
            onTriggered: {
                Finder.open()
                page.push("FinderPage", { place: page.place, placeName: page.placeName })
            }
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        Text {
            objectName: "placeEmpty"
            visible: page.stills.length === 0
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.sucher.none_here")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
        }
        Repeater {
            model: page.stills

            CutButton {
                id: still

                required property var modelData

                objectName: "placeStill"
                Layout.fillWidth: true
                implicitHeight: shot.height + KanteStyle.unit(48)
                accessibleName: (modelData.name !== "" ? modelData.name : modelData.time) + ", " + modelData.focal
                onClicked: page.push("StillPage", { stillId: still.modelData.id })

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: KanteStyle.unit(8)
                    spacing: KanteStyle.unit(4)

                    Image {
                        id: shot

                        Layout.fillWidth: true
                        Layout.preferredHeight: width * (sourceSize.height > 0 ? sourceSize.height / sourceSize.width : 0.5)
                        fillMode: Image.PreserveAspectFit
                        asynchronous: true
                        sourceSize.width: page.thumbPixels
                        source: "file://" + still.modelData.file
                    }
                    Text {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        text: [still.modelData.name, still.modelData.time, still.modelData.focal].filter(t => t !== "").join(" · ")
                        color: KanteStyle.textColor
                        font: KanteStyle.labelFont()
                    }
                }
            }
        }
    }
}
