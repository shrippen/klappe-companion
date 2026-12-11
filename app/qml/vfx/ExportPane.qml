import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// LF-60: the day as a ZIP. The gaps are named first (LF-50); the export stays possible. The ZIP
// is made on the tap of "ZIP teilen" (share sheet at once) or "In Ordner speichern", never on
// every change of the data.
Item {
    id: pane

    required property var start
    property bool active: false
    property bool stale: true
    property var gaps: []
    // The finished ZIP of the day, "" until one was made; a change of the data makes it stale.
    property string path: ""
    // The day's close mark (LF-76) as the day's view gives it: `{state, text}`.
    readonly property var close: pane.start.day ? pane.start.day.close : null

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

    // The close mark knows the ZIP is out. That rereads the page, which forgets the file: it is
    // still the day's, so its name comes back.
    function shared() {
        const path = pane.path
        Vfx.dayShared(pane.start.shownDay)
        pane.path = path
    }

    // Builds the ZIP and returns its path, "" if it failed.
    function make() {
        const made = Data.parse(Vfx.exportDay(pane.start.shownDay))
        if (!made) {
            return ""
        }
        pane.gaps = made.gaps
        pane.path = made.path
        return made.path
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
                objectName: "closeMark"
                visible: pane.close !== null && pane.close.state !== "never"
                Layout.fillWidth: true
                kind: pane.close?.state === "closed" ? KanteCallout.Kind.Ok : KanteCallout.Kind.Warn
                autoHide: false
                text: pane.close ? pane.close.text : ""
            }
            KanteCallout {
                visible: pane.gaps.length > 0
                Layout.fillWidth: true
                kind: KanteCallout.Kind.Warn
                autoHide: false
                title: Texts.t("ui.export.gaps")
                text: Texts.t("ui.export.gaps_hint")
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
                            text: gap.modelData.missing.concat(gap.modelData.warnings.map(w => Data.WARN_SIGN + w)).join(", ")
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
                text: Texts.t("ui.export.complete")
            }
            ContentsLines {
                Layout.fillWidth: true
                contents: pane.start.day ? pane.start.day.contents : null
                prefix: "zip"
            }
            Text {
                visible: pane.path !== ""
                Layout.fillWidth: true
                text: Data.baseName(pane.path)
                color: KanteStyle.focusColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            }
            ShareActions {
                objectName: "zipShare"
                path: pane.path
                fileName: pane.path !== "" ? Data.baseName(pane.path) : pane.start.shownDay + ".zip"
                mime: "application/zip"
                make: pane.make
                shareText: Texts.t("ui.export.share")
                onFinished: pane.shared()
            }
            KanteButton {
                objectName: "closeStart"
                Layout.fillWidth: true
                Layout.topMargin: KanteStyle.unit(8)
                size: KanteButton.Size.Large
                text: Texts.t("ui.close.start")
                onClicked: pane.Window.window.pages.open("vfx/ClosePage", { start: pane.start })
            }
        }
    }
}
