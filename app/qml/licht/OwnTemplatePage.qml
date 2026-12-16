import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"
import "../shell/data.js" as Data

// A false colour template of the project's own (E-29): its name and its bands, each a colour and
// from which to which brightness it lies. Saved while it is typed; bands that cannot be shown are
// not kept, the line under the scale says so.
//
//   ▓▓──▓▓▓────▓▓──────▓   the scale as kept
//   0 %      50 %    100 %
//   ■ [Grün        v] [×]
//     [38  ] – [42  ] %
ShellPage {
    id: page

    property string templateId: ""
    // As kept, and the bands as they are typed: these keep their order while the fields stand.
    property var view: ({ name: "", bands: [], colors: [], room: false })
    property var rows: []
    property bool wrong: false
    readonly property bool wide: width >= KanteStyle.unit(560)

    objectName: "ownTemplatePage"
    folder: "licht/"
    title: page.view.name

    onReload: page.read()
    onTemplateIdChanged: page.read()

    function read() {
        const kept = page.templateId === "" ? null : Data.parse(Light.ownTemplate(page.templateId))
        if (kept === null || page.gone) {
            return
        }
        page.view = kept
        // What is typed stands until it is kept.
        if (saver.editOwner !== "") {
            return
        }
        page.rows = kept.bands.map(b => ({ from: b.from, to: b.to, color: b.color }))
        page.wrong = false
        if (!name.activeFocus) {
            name.text = kept.name
        }
    }

    function change(index, values) {
        page.rows = page.rows.map((row, i) => i === index ? Object.assign({}, row, values) : row)
        saver.typed()
    }

    // The band's own row goes with it: nothing of it may run after.
    function drop(index) {
        saver.typed()
        page.rows = page.rows.filter((_, i) => i !== index)
        page.finish()
    }

    function save() {
        const id = saver.editOwner
        if (id === "") {
            return
        }
        const kept = Light.setTemplate(id, JSON.stringify({ name: name.text, bands: page.rows }))
        page.wrong = !kept
        if (kept) {
            page.view = Data.parse(Light.ownTemplate(id)) ?? page.view
        }
    }

    // The input is done: the bands in their order again.
    function finish() {
        page.save()
        if (!page.wrong) {
            saver.settle()
            page.read()
        }
    }

    SaveWhileTyping {
        id: saver

        owner: page.templateId
        onDue: page.save()
    }
    ConfirmDialog {
        id: removeAsk

        objectName: "templateRemoveAsk"
        heading: Texts.t("ui.light.template.remove")
        question: Texts.t("ui.light.template.remove_ask")
        onAccepted: {
            page.gone = true
            saver.settle()
            if (Light.removeTemplate(page.templateId)) {
                page.leave()
                return
            }
            page.gone = false
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        KanteTextField {
            id: name

            objectName: "templateName"
            Layout.fillWidth: true
            placeholderText: Texts.t("ui.light.template.name")
            Accessible.name: Texts.t("ui.light.template.name")
            onTextEdited: saver.typed()
            onEditingFinished: page.finish()
        }
        // Grey from black to white, the bands over it.
        Rectangle {
            // Not `scale`: in a band that is its own property.
            id: strip

            objectName: "templateScale"
            Layout.fillWidth: true
            implicitHeight: KanteStyle.unit(32)
            gradient: Gradient {
                orientation: Gradient.Horizontal

                GradientStop { position: 0; color: KanteStyle.stageColor }
                GradientStop { position: 1; color: KanteStyle.stageTextColor }
            }
            Accessible.role: Accessible.Graphic
            Accessible.name: Texts.t("ui.light.template.level")

            Repeater {
                model: page.view.bands

                Rectangle {
                    required property var modelData

                    objectName: "scaleBand"
                    x: modelData.low * strip.width
                    width: Math.max(1, (modelData.high - modelData.low) * strip.width)
                    height: strip.height
                    color: KanteStyle.exposureColor(modelData.color)
                }
            }
        }
        RowLayout {
            Layout.fillWidth: true
            Layout.topMargin: -KanteStyle.unit(8)

            component Mark: Text {
                color: KanteStyle.mutedTextColor
                font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
            }

            Mark { text: "0 %" }
            Mark {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: Texts.t("ui.light.template.level")
            }
            Mark { text: "100 %" }
        }
        Text {
            objectName: "templateWrong"
            visible: page.wrong
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.light.template.wrong")
            color: KanteStyle.warningColor
            font: KanteStyle.defaultFont
        }

        Repeater {
            // Its length only: a field being typed in stays.
            model: page.rows.length

            GridLayout {
                id: line

                required property int index
                readonly property var band: page.rows[line.index] ?? { from: "", to: "", color: "" }

                Layout.fillWidth: true
                columnSpacing: KanteStyle.unit(8)
                rowSpacing: KanteStyle.unit(4)

                component Percent: KanteTextField {
                    id: field

                    property string kept: ""
                    signal edited()

                    Layout.fillWidth: true
                    Layout.preferredWidth: KanteStyle.unit(72)
                    Layout.preferredHeight: KanteStyle.unit(48)
                    inputMethodHints: Qt.ImhFormattedNumbersOnly
                    onKeptChanged: {
                        if (field.text !== field.kept) {
                            field.text = field.kept
                        }
                    }
                    onTextEdited: field.edited()
                    onEditingFinished: page.finish()
                }

                Rectangle {
                    Layout.row: 0
                    Layout.column: 0
                    implicitWidth: KanteStyle.unit(24)
                    implicitHeight: KanteStyle.unit(24)
                    color: KanteStyle.exposureColor(line.band.color)
                }
                KanteComboBox {
                    objectName: "bandColor"
                    Layout.row: 0
                    Layout.column: 1
                    Layout.fillWidth: true
                    Layout.preferredWidth: KanteStyle.unit(150)
                    Layout.preferredHeight: KanteStyle.unit(48)
                    Accessible.name: Texts.t("ui.light.template.color")
                    model: page.view.colors
                    textRole: "text"
                    currentIndex: page.view.colors.findIndex(c => c.color === line.band.color)
                    onActivated: index => {
                        page.change(line.index, { color: page.view.colors[index].color })
                        page.finish()
                    }
                }
                RowLayout {
                    Layout.row: page.wide ? 0 : 1
                    Layout.column: page.wide ? 2 : 1
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(8)

                    Percent {
                        objectName: "bandFrom"
                        kept: line.band.from
                        Accessible.name: Texts.t("ui.light.template.from")
                        onEdited: page.change(line.index, { from: text })
                    }
                    Text {
                        text: "–"
                        color: KanteStyle.mutedTextColor
                        font: KanteStyle.defaultFont
                    }
                    Percent {
                        objectName: "bandTo"
                        kept: line.band.to
                        Accessible.name: Texts.t("ui.light.template.to")
                        onEdited: page.change(line.index, { to: text })
                    }
                    Text {
                        text: "%"
                        color: KanteStyle.mutedTextColor
                        font: KanteStyle.defaultFont
                    }
                }
                KanteButton {
                    objectName: "bandRemove"
                    // The last one stays: a scale without a band shows nothing.
                    visible: page.rows.length > 1
                    Layout.row: 0
                    Layout.column: page.wide ? 3 : 2
                    Layout.preferredWidth: KanteStyle.unit(48)
                    Layout.preferredHeight: KanteStyle.unit(48)
                    // The phone's style pads so much that the sign had no room.
                    leftPadding: KanteStyle.unit(8)
                    rightPadding: KanteStyle.unit(8)
                    text: "×"
                    Accessible.name: Data.fill(Texts.t("ui.light.template.band_remove"), [line.band.from, line.band.to])
                    onClicked: page.drop(line.index)
                }
            }
        }
        KanteButton {
            objectName: "bandAdd"
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(48)
            enabled: page.view.room && !page.wrong
            text: Texts.t("ui.light.template.band_add")
            onClicked: {
                page.finish()
                if (!page.wrong && Light.addBand(page.templateId)) {
                    page.read()
                }
            }
        }
        KanteButton {
            objectName: "templateRemove"
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(48)
            emphasis: KanteButton.Emphasis.Destructive
            text: Texts.t("ui.light.template.remove")
            onClicked: removeAsk.open()
        }
    }
}
