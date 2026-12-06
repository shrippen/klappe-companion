import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// One filter (LF-48): its name and its strengths. A tap on a strength removes it; values already
// saved with it stay.
VfxPage {
    id: page

    required property string filterId
    property var filter: null

    title: filter ? filter.name : ""

    onReload: {
        const all = Data.parse(Vfx.filterList()) ?? []
        page.filter = all.find(f => f.id === page.filterId) ?? null
    }

    function edit(part) {
        Vfx.editFilter(page.filterId, JSON.stringify(part))
    }

    function addStrength(text) {
        const clean = text.trim()
        if (page.filter.strengths.indexOf(clean) < 0) {
            page.edit({ strengths: page.filter.strengths.concat([clean]) })
        }
    }

    function removeStrength(text) {
        page.edit({ strengths: page.filter.strengths.filter(s => s !== text) })
    }

    ConfirmDialog {
        id: removal

        question: Data.fill(Texts.t("ui.filter.delete_ask"), [page.filter ? page.filter.name : ""])
        onAccepted: {
            page.leave()
            Vfx.remove("filter", page.filterId)
        }
    }
    NameDialog {
        id: naming

        label: Texts.t("ui.filter.strength")
        onChosen: name => page.addStrength(name)
    }

    ColumnLayout {
        spacing: KanteStyle.unit(10)
        visible: page.filter !== null

        TextCell {
            Layout.fillWidth: true
            live: false
            row: ({ label: Texts.t("ui.filter.name"), value: page.filter ? page.filter.name : "" })
            onCommit: value => page.edit({ name: value ?? "" })
        }
        Text {
            Layout.fillWidth: true
            text: Texts.t("ui.filter.strengths")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
        }
        Text {
            visible: page.filter !== null && page.filter.strengths.length === 0
            Layout.fillWidth: true
            text: Texts.t("ui.filter.without_strength")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
        }
        Flow {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(6)

            Repeater {
                model: page.filter ? page.filter.strengths : []

                CutButton {
                    id: chip

                    required property string modelData

                    implicitHeight: KanteStyle.unit(48)
                    implicitWidth: Math.max(chipLabel.implicitWidth + KanteStyle.unit(28), KanteStyle.unit(48))
                    accessibleName: Data.fill(Texts.t("ui.filter.remove"), [modelData])
                    onClicked: page.removeStrength(modelData)

                    Text {
                        id: chipLabel

                        anchors.centerIn: parent
                        text: chip.modelData + "  ×"
                        color: KanteStyle.textColor
                        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                    }
                }
            }
        }
        KanteButton {
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(52)
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Data
            text: "+ " + Texts.t("ui.filter.strength_add")
            onClicked: {
                naming.name = ""
                naming.open()
            }
        }
        KanteButton {
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            destructive: true
            emphasis: KanteButton.Emphasis.Quiet
            text: Texts.t("ui.delete")
            onClicked: removal.open()
        }
    }
}
