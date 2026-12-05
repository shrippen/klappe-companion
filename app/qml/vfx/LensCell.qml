import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"

// The lens of the take: the project's lenses as chips (LF-14), a tap chooses. "+ Objektiv"
// makes a lens by its name and chooses it at once, without leaving the take (QA Q1-02);
// focal length and optics are set later in the lens list.
ColumnLayout {
    id: cell

    property var row: ({})
    property bool big: false
    readonly property var lenses: row.kind ? row.kind.lenses : []

    signal commit(var value)

    spacing: KanteStyle.unit(4)

    NameDialog {
        id: naming

        label: Texts.t("ui.lens.name")
        onChosen: name => {
            const id = Vfx.addLens(name)
            if (id !== "") {
                cell.commit(id)
            }
        }
    }

    Text {
        Layout.fillWidth: true
        text: (cell.row.label ?? "") + (cell.row.changed ? "  Δ" : "")
        elide: Text.ElideRight
        color: cell.row.gap ? KanteStyle.warningColor : KanteStyle.mutedTextColor
        font: KanteStyle.labelFont()
    }
    Flow {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(6)

        Repeater {
            model: cell.lenses

            CutButton {
                id: chip

                required property var modelData
                readonly property bool chosen: cell.row.value === modelData.id

                implicitHeight: KanteStyle.unit(48)
                implicitWidth: label.implicitWidth + KanteStyle.unit(28)
                color: chosen ? KanteStyle.primaryColor : KanteStyle.cardColor
                edge: !chosen && cell.row.gap ? KanteStyle.warningColor : "transparent"
                accessibleName: modelData.name
                onClicked: cell.commit(chosen ? null : modelData.id)

                Text {
                    id: label

                    anchors.centerIn: parent
                    text: chip.modelData.name
                    color: chip.chosen ? KanteStyle.primaryTextColor : KanteStyle.textColor
                    font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
                }
            }
        }
        // One more lens, chosen at once.
        CutButton {
            implicitHeight: KanteStyle.unit(48)
            implicitWidth: more.implicitWidth + KanteStyle.unit(28)
            edge: cell.lenses.length === 0 && cell.row.gap ? KanteStyle.warningColor : "transparent"
            accessibleName: Texts.t("ui.lens.add")
            onClicked: {
                naming.name = ""
                naming.open()
            }

            Text {
                id: more

                anchors.centerIn: parent
                text: "+ " + Texts.t("ui.lens.add")
                color: KanteStyle.focusColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
            }
        }
    }
}
