import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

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
                accessibleName: modelData.slate.label
                onClicked: {
                    page.start.jump("take", modelData.id)
                    page.leave()
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: KanteStyle.unit(14)
                    anchors.rightMargin: KanteStyle.unit(14)

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Text {
                            Layout.fillWidth: true
                            text: item.modelData.slate.label
                            color: KanteStyle.strongTextColor
                            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
                        }
                        // What changed against the previous take, as the session worded it.
                        Text {
                            objectName: "changes"
                            Layout.fillWidth: true
                            visible: text !== ""
                            text: item.modelData.changes
                            elide: Text.ElideRight
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.smallFont
                        }
                    }
                    Text {
                        visible: item.modelData.incomplete
                        text: Texts.t("ui.open.mark")
                        color: KanteStyle.warningColor
                        font: KanteStyle.labelFont()
                    }
                    Text {
                        objectName: "time"
                        text: item.modelData.time_text
                        color: KanteStyle.focusColor
                        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                    }
                }
            }
        }

        // Deleted takes wait here once the undo toast is gone.
        KanteButton {
            objectName: "trashButton"
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(12)
            text: Texts.t("ui.trash")
            onClicked: page.push("shell/TrashPage", {})
        }
    }
}
