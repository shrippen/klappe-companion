import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data
import "../shell"

// LF-51: what is open on the day: the day itself, incomplete takes and splats with what is
// missing. A tap goes to the take, splat or day.
Item {
    id: pane

    required property var start
    property bool active: false
    property bool stale: true
    property var items: []

    function refreshIfStale() {
        if (!pane.stale || !pane.active) {
            return
        }
        pane.stale = false
        const view = Data.parse(Vfx.openView(pane.start.shownDay))
        pane.items = view ? view.items : []
    }
    onActiveChanged: refreshIfStale()

    KanteEmptyState {
        visible: pane.items.length === 0
        anchors.fill: parent
        title: Texts.t("ui.open.none")
        text: Texts.t("ui.open.none_hint")
    }
    Flickable {
        visible: pane.items.length > 0
        anchors.fill: parent
        clip: true
        contentHeight: list.implicitHeight + KanteStyle.unit(16)
        boundsBehavior: Flickable.StopAtBounds

        ColumnLayout {
            id: list

            x: KanteStyle.unit(12)
            y: KanteStyle.unit(8)
            width: parent.width - 2 * KanteStyle.unit(12)
            spacing: KanteStyle.unit(6)

            Repeater {
                model: pane.items

                CutButton {
                    id: item

                    required property var modelData

                    Layout.fillWidth: true
                    implicitHeight: Math.max(KanteStyle.unit(64), texts.implicitHeight + KanteStyle.unit(20))
                    edge: KanteStyle.warningColor
                    accessibleName: modelData.place
                    onClicked: pane.start.jump(modelData.kind, modelData.id)

                    ColumnLayout {
                        id: texts

                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.leftMargin: KanteStyle.unit(14)
                        anchors.rightMargin: KanteStyle.unit(14)
                        spacing: KanteStyle.unit(2)

                        Text {
                            text: Texts.t("ui.kind." + item.modelData.kind) + " · " + item.modelData.place
                            color: KanteStyle.strongTextColor
                            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
                        }
                        Text {
                            visible: item.modelData.missing.length > 0
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            text: Texts.t("ui.open.missing") + " " + item.modelData.missing.join(", ")
                            color: KanteStyle.warningColor
                            font: KanteStyle.defaultFont
                        }
                        // A warning is no gap: the slate twice in the day (Q3-03).
                        Repeater {
                            model: item.modelData.warnings

                            Text {
                                required property string modelData

                                Layout.fillWidth: true
                                wrapMode: Text.Wrap
                                text: Data.WARN_SIGN + modelData
                                color: KanteStyle.negativeTextColor
                                font: KanteStyle.defaultFont
                            }
                        }
                    }
                }
            }
        }
    }
}
