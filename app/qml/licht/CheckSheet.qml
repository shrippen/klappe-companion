import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data

// The setup's checks over the camera, once in a setup after a wall is kept (owner, 15.12.2026).
// Each tick holds at once, also for the wall just kept; none has to be set. Made at its first
// `open()`, not with the page (NF-08).
Item {
    id: root

    visible: false

    function open() {
        dialog.active = true
        Light.checksAsked()
        dialog.item.read()
        dialog.item.open()
    }

    Loader {
        id: dialog

        active: false

        sourceComponent: KanteDialog {
            id: sheet

            property var checks: []

            function read() {
                sheet.checks = Data.parse(Light.homeView())?.checks ?? []
            }

            objectName: "checkSheet"
            parent: QQC2.Overlay.overlay
            // As in `ViewSheet`: centred by its own size, not the one it grows through.
            x: (parent.width - width) / 2
            y: (parent.height - height) / 2
            modal: true
            size: KanteDialog.Size.Large

            Connections {
                target: Light
                enabled: sheet.visible

                function onChanged() {
                    sheet.read()
                }
            }

            ColumnLayout {
                anchors.fill: parent
                spacing: KanteStyle.unit(8)

                RowLayout {
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(8)

                    Text {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        text: Texts.t("ui.light.checks")
                        color: KanteStyle.strongTextColor
                        font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.3)
                    }
                    KanteButton {
                        objectName: "checksDone"
                        Layout.minimumWidth: implicitWidth
                        Layout.preferredHeight: KanteStyle.unit(48)
                        text: Texts.t("ui.done")
                        onClicked: sheet.close()
                    }
                }
                Flickable {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    implicitHeight: list.implicitHeight
                    contentHeight: list.implicitHeight
                    clip: true

                    CheckList {
                        id: list

                        width: parent.width
                        checks: sheet.checks
                        onTurned: id => Light.toggleKeptCheck(id)
                    }
                }
            }
        }
    }
}
