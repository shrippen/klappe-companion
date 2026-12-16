import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell"
import "../shell/data.js" as Data

// The look LUTs of the monitor (owner, 14.12.2026): loaded from a .cube file, one shown on the
// picture view. Each says the space it expects (LogC3, ACEScct, Rec.709): the app turns the
// phone's picture into it before the LUT.
//
//   LOOKS (LUT)
//   [● Show LUT      LogC3 ]   a tap shows it
//   [LogC3][ACEScct][Rec.709]  the shown one's input
//   [LUT laden]   [Entfernen]
ColumnLayout {
    id: section

    // Whose look the choice is kept in: `Light` or `Sucher`. The loaded LUTs are one list for both.
    property var keeper: Light
    // `Light.luts` and the look's chosen one.
    property var luts: []
    property string shown: ""
    readonly property var current: section.luts.find(l => l.id === section.shown) ?? null
    readonly property var inputs: ["logc3", "acescct", "rec709"]

    // The look shown or its LUT changed: the page reads both again.
    signal changed()

    function read() {
        section.luts = Data.parse(Light.luts()) ?? []
        section.shown = (Data.parse(section.keeper.look()) ?? {}).lut ?? ""
    }

    function show(id) {
        const look = Data.parse(section.keeper.look()) ?? {}
        look.lut = id
        look.lut_on = true
        if (section.keeper.setLook(JSON.stringify(look))) {
            section.shown = id
            section.changed()
        }
    }

    spacing: KanteStyle.unit(8)

    KanteSectionLabel {
        Layout.fillWidth: true
        text: Texts.t("ui.light.luts")
        rule: true
    }
    Text {
        visible: section.luts.length === 0
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        text: Texts.t("ui.light.luts_none")
        color: KanteStyle.mutedTextColor
        font: KanteStyle.defaultFont
    }
    Repeater {
        model: section.luts

        KanteButton {
            required property var modelData

            objectName: "lutItem"
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(48)
            emphasis: modelData.id === section.shown ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Quiet
            text: modelData.name + " · " + Texts.t(modelData.here === false ? "ui.light.lut_waits" : "ui.light.lut_input." + modelData.input)
            onClicked: section.show(modelData.id)
        }
    }
    RowLayout {
        visible: section.current !== null
        Layout.fillWidth: true
        spacing: KanteStyle.unit(6)

        Repeater {
            model: section.inputs

            KanteButton {
                required property string modelData

                objectName: "lutInput_" + modelData
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                emphasis: section.current?.input === modelData ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Quiet
                text: Texts.t("ui.light.lut_input." + modelData)
                onClicked: {
                    if (Light.setLutInput(section.shown, modelData)) {
                        section.read()
                        section.changed()
                    }
                }
            }
        }
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(6)

        KanteButton {
            objectName: "lutLoad"
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(48)
            text: Texts.t("ui.light.lut_load")
            onClicked: {
                picker.active = true
                picker.item.open()
            }
        }
        KanteButton {
            objectName: "lutRemove"
            visible: section.current !== null
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(48)
            text: Texts.t("ui.light.lut_remove")
            onClicked: {
                removeAsk.active = true
                removeAsk.item.open()
            }
        }
    }

    // A sync may bring one, or its file.
    Reread {
        page: section
        source: Shell
        ready: Shell.ready
        onReread: section.read()
    }

    // Made at the first use.
    Loader {
        id: picker

        active: false

        sourceComponent: FileDialog {
            title: Texts.t("ui.light.lut_load")
            fileMode: FileDialog.OpenFile
            nameFilters: ["Cube LUT (*.cube)"]
            onAccepted: {
                const file = Platform.copyIn(selectedFile)
                const name = String(selectedFile).split("/").pop()
                if (file === "") {
                    return
                }
                const id = Light.addLut(file, decodeURIComponent(name))
                if (id !== "") {
                    section.read()
                    section.show(id)
                }
            }
        }
    }
    Loader {
        id: removeAsk

        active: false

        sourceComponent: ConfirmDialog {
            heading: Texts.t("ui.light.lut_remove")
            question: Texts.t("ui.light.lut_remove_ask")
            onAccepted: {
                if (Light.removeLut(section.shown)) {
                    section.read()
                    section.changed()
                }
            }
        }
    }
}
