import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data

// The stills of the project by location, opened from the viewfinder (E-30). Back goes to the
// viewfinder, or to the start page when its thumb bar opened it (`direct`); a location's page opens
// the viewfinder there.
ShellPage {
    id: page

    property bool hasProject: false
    // `Sucher.gallery`: the locations with their newest stills.
    property var places: []

    // Opened from the start page's thumb bar: back goes there, not to the camera.
    property bool direct: false
    onOpenedChanged: {
        if (!page.opened) {
            page.direct = false
        }
    }

    folder: "sucher/"
    title: Texts.t("ui.sucher.title")
    onReload: page.read()

    // Draws the page once before it is opened (PageCache).
    function warm() {
        page.read()
    }

    function read() {
        page.hasProject = Sucher.hasProject()
        if (!page.hasProject) {
            return
        }
        page.places = Data.parse(Sucher.gallery()) ?? []
    }

    function toCamera() {
        page.swap("FinderPage", {})
    }

    function back() {
        if (page.direct) {
            page.close()
            return
        }
        page.toCamera()
    }

    // The system's back too.
    onBackRequested: event => {
        event.accepted = true
        page.back()
    }

    footer: KanteThumbBar {
        objectName: "sucherBar"
        mainAction: QQC2.Action {
            text: Texts.t("ui.sucher.open")
            enabled: Finder.available && page.hasProject
            onTriggered: page.toCamera()
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        Text {
            objectName: "sucherNoProject"
            visible: !page.hasProject
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.sucher.no_project")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
        }
        Text {
            visible: page.hasProject && !Finder.available
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.sucher.no_camera")
            color: KanteStyle.warningColor
            font: KanteStyle.defaultFont
        }

        SectionHead {
            visible: page.hasProject
            title: Texts.t("ui.sucher.places")
        }
        Repeater {
            model: page.hasProject ? page.places : []

            ColumnLayout {
                id: place

                required property var modelData

                Layout.fillWidth: true
                spacing: 0

                CutButton {
                    objectName: "sucherPlace"
                    Layout.fillWidth: true
                    implicitHeight: KanteStyle.unit(48)
                    accessibleName: place.modelData.name + ", " + place.modelData.count
                    onClicked: page.push("PlacePage", { place: place.modelData.id, placeName: place.modelData.name })

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: KanteStyle.unit(14)
                        anchors.rightMargin: KanteStyle.unit(14)
                        spacing: KanteStyle.unit(8)

                        Text {
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                            text: place.modelData.name
                            color: KanteStyle.strongTextColor
                            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
                        }
                        Text {
                            text: Texts.number(place.modelData.count) + " ›"
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
                        }
                    }
                }
                // Its newest, as many as fit in one row.
                RowLayout {
                    id: newest

                    readonly property int fitting: Math.max(3, Math.floor(width / KanteStyle.unit(120)))

                    visible: place.modelData.newest.length > 0
                    Layout.fillWidth: true
                    Layout.topMargin: KanteStyle.unit(6)
                    uniformCellSizes: true
                    spacing: KanteStyle.unit(6)

                    Repeater {
                        model: newest.fitting

                        Item {
                            id: cell

                            required property int index
                            readonly property var still: place.modelData.newest[cell.index] ?? null

                            Layout.fillWidth: true
                            implicitHeight: tile.implicitHeight

                            PictureTile {
                                id: tile

                                objectName: "sucherNewest"
                                visible: cell.still !== null
                                width: parent.width
                                height: implicitHeight
                                file: cell.still?.file ?? ""
                                Accessible.name: cell.still ? [cell.still.name, cell.still.time, cell.still.focal].filter(t => t !== "").join(", ") : ""
                                onClicked: page.push("StillPage", { stillId: cell.still.id })
                            }
                        }
                    }
                }
            }
        }
    }
}
