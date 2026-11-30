import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// The lens of the take: the project's lenses as chips (LF-14), a tap chooses. With no lens in
// the list a hint and a tap to the list.
ColumnLayout {
    id: cell

    property var row: ({})
    property bool big: false
    readonly property var lenses: row.kind ? row.kind.lenses : []

    signal commit(var value)

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    spacing: KanteStyle.unit(4)

    Text {
        Layout.fillWidth: true
        text: (cell.row.label ?? "") + (cell.row.changed ? "  Δ" : "")
        elide: Text.ElideRight
        color: cell.row.gap ? KanteStyle.warningColor : KanteStyle.mutedTextColor
        font: KanteStyle.labelFont()
    }
    CutButton {
        visible: cell.lenses.length === 0
        Layout.fillWidth: true
        implicitHeight: KanteStyle.unit(52)
        edge: cell.row.gap ? KanteStyle.warningColor : "transparent"
        accessibleName: cell.tr("ui.lens.none")
        onClicked: cell.Window.window.pageStack.push(Qt.resolvedUrl("LensListPage.qml"))

        Text {
            anchors.verticalCenter: parent.verticalCenter
            x: KanteStyle.unit(12)
            text: cell.tr("ui.lens.none") + "  ›"
            color: KanteStyle.focusColor
            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
        }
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
    }
}
