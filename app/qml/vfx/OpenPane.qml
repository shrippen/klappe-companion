import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// LF-51: what is open on the day: the day itself, incomplete takes and splats with what is
// missing. A tap goes to the take, splat or day. Above them LF-77: the VFX shots of the
// day's scenes with their state; display only.
Item {
    id: pane

    required property var start
    property bool active: false
    property bool stale: true
    property var items: []
    // The day's VFX shots (LF-77): `{ note, shots }`.
    property var shotsView: ({ note: null, shots: [] })

    function refreshIfStale() {
        if (!pane.stale || !pane.active) {
            return
        }
        pane.stale = false
        const view = Data.parse(Vfx.openView(pane.start.shownDay))
        pane.items = view ? view.items : []
        pane.shotsView = Data.parse(Vfx.dayShots(pane.start.shownDay)) ?? { note: null, shots: [] }
    }
    onActiveChanged: refreshIfStale()

    Flickable {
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

            KanteSectionLabel {
                Layout.fillWidth: true
                text: Texts.t("ui.shots.title")
                rule: true
            }
            Text {
                visible: pane.shotsView.note !== null
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: pane.shotsView.note ?? ""
                color: KanteStyle.mutedTextColor
                font: KanteStyle.defaultFont
            }
            KanteButton {
                objectName: "linkKlappe"
                visible: pane.shotsView.linkable ?? false
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.shots.link")
                onClicked: pane.Window.window.pages.open("shell/AccountPage", {})
            }
            Repeater {
                model: pane.shotsView.shots

                DayShotCard {
                    required property var modelData

                    Layout.fillWidth: true
                    shot: modelData
                }
            }

            KanteEmptyState {
                visible: pane.items.length === 0
                Layout.fillWidth: true
                Layout.topMargin: KanteStyle.unit(12)
                title: Texts.t("ui.open.none")
                text: Texts.t("ui.open.none_hint")
            }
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
                            text: item.modelData.kind_text + " · " + item.modelData.place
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
