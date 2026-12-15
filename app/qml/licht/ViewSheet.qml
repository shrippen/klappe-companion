import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "views.js" as Views

// What the gear opens, in the middle of the window (owner, 15.12.2026): the settings of the view
// shown first, then those of the others. A choice holds at once and closes the sheet. Made at its
// first `open()`, not with the page (NF-08).
//
//   ┌ Einstellungen der Ansicht ─┐
//   │ FALSCHFARBE                │   the view shown
//   │ [Wand][ARRI][RED]…         │
//   │ RAHMEN                     │   then the rest, in the wheel's order
//   │ [2,39 : 1]…                │
//   └────────────────────────────┘
Item {
    id: root

    property var look: ({})
    // The view shown: its section stands first.
    property string viewId: ""
    // The sections offered: the Sucher has the frame only.
    property var sections: ["false_color", "picture", "wave"]
    property bool canChart: true

    signal changed(string key, var value)
    signal chart()

    visible: false

    function open() {
        dialog.active = true
        dialog.item.open()
    }

    Component {
        id: colors

        ChoiceList {
            choices: Views.TEMPLATES.map(v => ({ value: v, text: Texts.t("ui.light.template." + v) }))
            current: root.look.false_template ?? Views.TEMPLATES[0]
            onChosen: value => {
                dialog.item.close()
                root.changed("false_template", value)
            }
        }
    }
    Component {
        id: waves

        ChoiceList {
            choices: Views.WAVE_MODES.map(v => ({ value: v, text: Texts.t("ui.light.wave_mode." + v) }))
            current: root.look.wave_mode ?? Views.WAVE_MODES[0]
            onChosen: value => {
                dialog.item.close()
                root.changed("wave_mode", value)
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
            objectName: "viewSheet"
            parent: QQC2.Overlay.overlay
            anchors.centerIn: parent
            modal: true
            size: KanteDialog.Size.Medium
            title: Texts.t("ui.camera.settings")
            standardButtons: QQC2.Dialog.Close
            rejectText: Texts.t("ui.done")
            onAboutToShow: scroll.contentY = 0

            Flickable {
                id: scroll

                anchors.fill: parent
                implicitHeight: list.implicitHeight
                contentHeight: list.implicitHeight
                clip: true

                ColumnLayout {
                    id: list

                    width: scroll.width
                    spacing: KanteStyle.unit(10)

                    Repeater {
                        model: root.sections.filter(s => s === root.viewId).concat(root.sections.filter(s => s !== root.viewId))

                        ColumnLayout {
                            id: section

                            required property string modelData

                            Layout.fillWidth: true
                            spacing: KanteStyle.unit(4)

                            KanteSectionLabel {
                                Layout.fillWidth: true
                                text: section.modelData === "picture" ? Texts.t("ui.light.frame.title") : Texts.t(Views.named(section.modelData).key)
                            }
                            Loader {
                                Layout.fillWidth: true
                                sourceComponent: ({ false_color: colors, picture: frames, wave: waves })[section.modelData]
                            }
                        }
                    }
                }
            }
        }
    }
}
