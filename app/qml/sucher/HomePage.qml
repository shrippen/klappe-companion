import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data

// The Sucher's first page (E-30): the project's camera format, what the bands of a still show, and
// the stills by location. "Sucher" in the thumb bar opens the viewfinder without a location; a
// location's page opens it there.
ShellPage {
    id: page

    property bool hasProject: false
    property var format: ({ name: "" })
    property var formats: []
    property var fields: ({ top: [], bottom: [], all: [] })
    property var places: []
    property var counts: ({})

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
        page.format = Data.parse(Sucher.format()) ?? page.format
        page.formats = Data.parse(Sucher.formats()) ?? []
        page.fields = Data.parse(Sucher.bandFields()) ?? page.fields
        page.places = Data.parse(Sucher.places()) ?? []
        page.counts = Data.parse(Sucher.counts()) ?? ({})
    }

    // The camera starts with the tap, its permission is asked there.
    function find(place, name) {
        Finder.open()
        page.push("FinderPage", { place: place, placeName: name })
    }

    // A field in a band or out of it; a field is in one band at most.
    function toggle(band, key) {
        const other = band === "top" ? "bottom" : "top"
        const next = { top: page.fields.top.slice(), bottom: page.fields.bottom.slice() }
        const at = next[band].indexOf(key)
        if (at >= 0) {
            next[band].splice(at, 1)
        } else {
            next[band].push(key)
            next[other] = next[other].filter(k => k !== key)
        }
        if (Sucher.setBandFields(JSON.stringify(next))) {
            page.read()
        }
    }

    footer: KanteThumbBar {
        objectName: "sucherBar"
        mainAction: QQC2.Action {
            text: Texts.t("ui.sucher.open")
            enabled: Finder.available && page.hasProject
            onTriggered: page.find("", "")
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

        SectionCard {
            visible: page.hasProject
            title: Texts.t("ui.sucher.format")

            KanteComboBox {
                objectName: "sucherFormat"
                Layout.fillWidth: true
                model: page.formats
                textRole: "name"
                currentIndex: page.formats.findIndex(f => f.name === page.format.name)
                onActivated: index => {
                    const f = page.formats[index]
                    Sucher.setFormat(f.name, f.width_mm, f.height_mm)
                    page.read()
                }
            }
        }

        SectionCard {
            visible: page.hasProject
            title: Texts.t("ui.sucher.bands")

            Repeater {
                model: ["top", "bottom"]

                ColumnLayout {
                    id: band

                    required property string modelData

                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(4)

                    Text {
                        text: Texts.t("ui.sucher.band." + band.modelData)
                        color: KanteStyle.mutedTextColor
                        font: KanteStyle.labelFont()
                    }
                    Flow {
                        Layout.fillWidth: true
                        spacing: KanteStyle.unit(6)

                        Repeater {
                            model: page.fields.all

                            KanteChip {
                                required property var modelData

                                objectName: "band_" + band.modelData + "_" + modelData.key
                                checkable: true
                                checked: (page.fields[band.modelData] ?? []).indexOf(modelData.key) >= 0
                                text: modelData.name
                                onClicked: page.toggle(band.modelData, modelData.key)
                            }
                        }
                    }
                }
            }
        }

        SectionHead {
            visible: page.hasProject
            title: Texts.t("ui.sucher.places")
        }
        Repeater {
            model: page.hasProject ? [{ id: "", name: Texts.t("ui.sucher.no_place") }].concat(page.places) : []

            CutButton {
                id: row

                required property var modelData
                readonly property int count: page.counts[modelData.id] ?? 0

                objectName: "sucherPlace"
                Layout.fillWidth: true
                implicitHeight: KanteStyle.unit(56)
                accessibleName: modelData.name + ", " + row.count
                onClicked: page.push("PlacePage", { place: row.modelData.id, placeName: row.modelData.name })

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: KanteStyle.unit(14)
                    anchors.rightMargin: KanteStyle.unit(14)
                    spacing: KanteStyle.unit(8)

                    Text {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        text: row.modelData.name
                        color: KanteStyle.strongTextColor
                        font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
                    }
                    Text {
                        text: Texts.number(row.count)
                        color: KanteStyle.mutedTextColor
                        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
                    }
                }
            }
        }
    }
}
