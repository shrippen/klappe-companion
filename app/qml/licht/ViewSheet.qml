import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "views.js" as Views

// What the gear opens, in the middle of the window (owner, 15.12.2026): one tab for each thing to
// set, that of the view shown first. No title and no foot: on a phone on its side they took half
// the height. A choice holds at once and closes the sheet. Made at its first `open()`, not with the
// page (NF-08).
//
//   ┌──────────────────────────────────────┐
//   │ Modus  FALSCHFARBE  Rahmen  Welle   ×│
//   │        ▔▔▔▔▔▔▔▔▔▔▔                   │
//   │ [ARRI]   [RED]   [Blackmagic]        │
//   │ [SmallHD]                            │
//   └──────────────────────────────────────┘
Item {
    id: root

    property var look: ({})
    // The view shown: the sheet opens with its section, or with the first where it has none.
    property string viewId: ""
    // The sections offered: the Sucher has the frame only.
    property var sections: ["mode", "false_color", "picture", "wave"]
    property bool canChart: true

    signal changed(string key, var value)
    signal chart()
    signal modeAsked(bool greenscreen)

    readonly property var names: ({ mode: "ui.light.mode", false_color: "ui.light.view.color", picture: "ui.light.frame.title", wave: "ui.light.view.wave" })

    visible: false

    function open() {
        dialog.active = true
        dialog.item.section = Math.max(0, root.sections.indexOf(root.viewId))
        dialog.item.open()
    }

    Component {
        id: modes

        GridLayout {
            columns: width < KanteStyle.unit(420) ? 1 : 2
            columnSpacing: KanteStyle.unit(8)
            rowSpacing: KanteStyle.unit(8)

            Repeater {
                model: ["monitor", "greenscreen"]

                KanteOptionTile {
                    required property string modelData
                    readonly property bool green: modelData === "greenscreen"

                    objectName: "mode_" + modelData
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    checked: green === (root.look.greenscreen ?? false)
                    text: Texts.t("ui.light.mode." + modelData)
                    hint: Texts.t("ui.light.mode_hint." + modelData)
                    onClicked: {
                        dialog.item.close()
                        root.modeAsked(green)
                    }
                }
            }
        }
    }
    Component {
        id: colors

        ChoiceList {
            choices: Views.offered(Views.TEMPLATES, root.look).map(v => ({ value: v, text: Texts.t("ui.light.template." + v) }))
            current: root.look[Views.templateKey(root.look)] ?? ""
            onChosen: value => {
                dialog.item.close()
                root.changed(Views.templateKey(root.look), value)
            }
        }
    }
    Component {
        id: waves

        ChoiceList {
            choices: Views.offered(Views.WAVE_MODES, root.look).map(v => ({ value: v, text: Texts.t("ui.light.wave_mode." + v) }))
            current: root.look[Views.waveKey(root.look)] ?? ""
            onChosen: value => {
                dialog.item.close()
                root.changed(Views.waveKey(root.look), value)
            }
        }
    }
    Component {
        id: frames

        FrameChoice {
            canChart: root.canChart
            ratio: root.look.frame_ratio ?? 0
            onChosen: ratio => {
                dialog.item.close()
                root.changed("frame_ratio", ratio)
                root.changed("frame_on", true)
            }
            onChart: {
                dialog.item.close()
                root.chart()
            }
        }
    }

    Loader {
        id: dialog

        active: false

        sourceComponent: KanteDialog {
            id: sheet

            property int section: 0

            objectName: "viewSheet"
            parent: QQC2.Overlay.overlay
            anchors.centerIn: parent
            modal: true
            size: KanteDialog.Size.Large
            onSectionChanged: scroll.contentY = 0

            ColumnLayout {
                anchors.fill: parent
                spacing: KanteStyle.unit(14)

                RowLayout {
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(8)

                    KanteTabBar {
                        objectName: "sheetTabs"
                        Layout.fillWidth: true
                        Layout.preferredHeight: KanteStyle.unit(48)
                        look: KanteTabBar.Look.Underline
                        accessibleName: Texts.t("ui.camera.settings")
                        model: root.sections.map(s => Texts.t(root.names[s]))
                        currentIndex: sheet.section
                        onActivated: index => sheet.section = index
                    }
                    KanteButton {
                        objectName: "sheetClose"
                        // As wide as it asks: the phone's style pads so much that 48 units left no
                        // room for the sign.
                        Layout.minimumWidth: Math.max(implicitWidth, KanteStyle.unit(48))
                        Layout.preferredHeight: KanteStyle.unit(48)
                        text: "×"
                        font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.4)
                        Accessible.name: Texts.t("ui.done")
                        onClicked: sheet.close()
                    }
                }
                Flickable {
                    id: scroll

                    objectName: "sheetScroll"
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    // As high as the highest tab: the sheet stays still from tab to tab.
                    implicitHeight: Math.max(content.implicitHeight, root.sections.length === 1 ? 0 : KanteStyle.unit(width < KanteStyle.unit(420) ? 300 : 132))
                    contentHeight: content.implicitHeight
                    clip: true

                    Loader {
                        id: content

                        width: scroll.width
                        sourceComponent: ({ mode: modes, false_color: colors, picture: frames, wave: waves })[root.sections[sheet.section]]
                    }
                }
            }
        }
    }
}
