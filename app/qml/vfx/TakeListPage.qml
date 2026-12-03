import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// All takes of the day, newest first; a tap shows the take on the take screen.
VfxPage {
    id: page

    required property var start
    readonly property var takes: start.day ? start.day.takes.slice().reverse() : []

    title: Texts.t("ui.take.all")

    ColumnLayout {
        spacing: KanteStyle.unit(6)

        Repeater {
            model: page.takes

            CutButton {
                id: item

                required property var modelData
                readonly property bool current: modelData.id === page.start.shownTake

                Layout.fillWidth: true
                implicitHeight: KanteStyle.unit(56)
                color: current ? KanteStyle.tint2Color : KanteStyle.cardColor
                edge: modelData.incomplete ? KanteStyle.warningColor : "transparent"
                accessibleName: Data.fill(Texts.t("ui.slate"), [modelData.slate.picture, modelData.slate.setup, modelData.slate.take])
                onClicked: {
                    page.start.jump("take", modelData.id)
                    page.leave()
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: KanteStyle.unit(14)
                    anchors.rightMargin: KanteStyle.unit(14)

                    Text {
                        Layout.fillWidth: true
                        text: Data.fill(Texts.t("ui.slate"), [item.modelData.slate.picture, item.modelData.slate.setup, item.modelData.slate.take])
                        color: KanteStyle.strongTextColor
                        font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
                    }
                    Text {
                        visible: item.modelData.incomplete
                        text: Texts.t("ui.open.mark")
                        color: KanteStyle.warningColor
                        font: KanteStyle.labelFont()
                    }
                    Text {
                        text: Data.clock(item.modelData.time)
                        color: KanteStyle.focusColor
                        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                    }
                }
            }
        }
    }
}
