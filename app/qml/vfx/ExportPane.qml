import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// LF-60: the day as a ZIP. The gaps are named first (LF-50); the export stays possible. The ZIP
// is made on a tap, never on every change of the data; the share dialog and "In Ordner
// speichern" work on the file in the outbox.
Item {
    id: pane

    required property var start
    property bool active: false
    property bool stale: true
    property var gaps: []
    // The finished ZIP of the day, "" until one was made; a change of the data makes it stale.
    property string path: ""

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    function refreshIfStale() {
        if (!pane.stale || !pane.active) {
            return
        }
        pane.stale = false
        pane.path = ""
        const view = Data.parse(Vfx.openView(pane.start.shownDay))
        pane.gaps = view ? view.items : []
    }
    onActiveChanged: refreshIfStale()

    function make() {
        const made = Data.parse(Vfx.exportDay(pane.start.shownDay))
        if (!made) {
            return
        }
        pane.gaps = made.gaps
        pane.path = made.path
    }

    Flickable {
        anchors.fill: parent
        clip: true
        contentHeight: column.implicitHeight + KanteStyle.unit(16)
        boundsBehavior: Flickable.StopAtBounds

        ColumnLayout {
            id: column

            x: KanteStyle.unit(12)
            y: KanteStyle.unit(8)
            width: parent.width - 2 * KanteStyle.unit(12)
            spacing: KanteStyle.unit(8)

            KanteCallout {
                visible: pane.gaps.length > 0
                Layout.fillWidth: true
                kind: KanteCallout.Kind.Warn
                autoHide: false
                title: pane.tr("ui.export.gaps")
                text: pane.tr("ui.export.gaps_hint")
            }
            Repeater {
                model: pane.gaps

                CutButton {
                    id: gap

                    required property var modelData

                    Layout.fillWidth: true
                    implicitHeight: Math.max(KanteStyle.unit(56), gapTexts.implicitHeight + KanteStyle.unit(16))
                    edge: KanteStyle.warningColor
                    accessibleName: modelData.place
                    onClicked: pane.start.jump(modelData.kind, modelData.id)

                    ColumnLayout {
                        id: gapTexts

                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.leftMargin: KanteStyle.unit(14)
                        anchors.rightMargin: KanteStyle.unit(14)
                        spacing: 0

                        Text {
                            text: gap.modelData.place
                            color: KanteStyle.strongTextColor
                            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
                        }
                        Text {
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            text: gap.modelData.missing.join(", ")
                            color: KanteStyle.warningColor
                            font: KanteStyle.smallFont
                        }
                    }
                }
            }
            KanteCallout {
                visible: pane.gaps.length === 0
                Layout.fillWidth: true
                kind: KanteCallout.Kind.Ok
                autoHide: false
                text: pane.tr("ui.export.complete")
            }
            KanteButton {
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(56)
                size: KanteButton.Size.Large
                emphasis: pane.path === "" ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                text: pane.tr("ui.export.make")
                onClicked: pane.make()
            }
            Text {
                visible: pane.path !== ""
                Layout.fillWidth: true
                text: Data.baseName(pane.path)
                color: KanteStyle.focusColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            }
            ShareActions {
                visible: pane.path !== ""
                path: pane.path
                fileName: Data.baseName(pane.path)
                mime: "application/zip"
            }
        }
    }
}
