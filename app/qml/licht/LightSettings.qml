import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"
import "../shell/data.js" as Data
import "../shell/views.js" as Views

// The module's section of the settings: all the camera page's gear offers, one below the other.
SectionCard {
    id: section

    // The settings page that shows it.
    property Item owner: null
    property var look: ({})
    // `Light.templates`.
    property var templates: []
    readonly property bool ownShown: (section.look.false_own ?? null) !== null

    title: Texts.t("ui.light.mode")

    function read() {
        section.look = Data.parse(Light.look()) ?? ({})
        section.templates = Data.parse(Light.templates()) ?? []
    }

    // Saved at once; shown if the session took it.
    function change(values) {
        // Read anew: the LUTs below write the look too.
        const next = Object.assign(Data.parse(Light.look()) ?? {}, values)
        if (Light.setLook(JSON.stringify(next))) {
            section.read()
        }
    }

    ModeChoice {
        Layout.fillWidth: true
        greenscreen: section.look.greenscreen ?? false
        onChosen: green => section.change({ greenscreen: green })
    }
    KanteSectionLabel {
        Layout.fillWidth: true
        text: Texts.t("ui.light.view.color")
        rule: true
    }
    ChoiceList {
        Layout.fillWidth: true
        choices: section.templates
        current: Views.template(section.look)
        onChosen: value => section.change(Views.templateValues(section.look, section.templates.find(t => t.value === value)))
    }
    // The project's own begin as a copy of the one shown.
    RowLayout {
        visible: !(section.look.greenscreen ?? false)
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)

        KanteButton {
            objectName: "templateAdd"
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Layout.preferredHeight: KanteStyle.unit(48)
            emphasis: KanteButton.Emphasis.Quiet
            text: Texts.t("ui.light.template.add")
            onClicked: {
                const id = Light.addTemplate()
                if (id !== "") {
                    section.owner.push("licht/OwnTemplatePage", { templateId: id })
                }
            }
        }
        KanteButton {
            objectName: "templateEdit"
            visible: section.ownShown
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Layout.preferredHeight: KanteStyle.unit(48)
            emphasis: KanteButton.Emphasis.Quiet
            text: Texts.t("ui.light.template.edit")
            onClicked: section.owner.push("licht/OwnTemplatePage", { templateId: section.look.false_own })
        }
    }
    KanteSectionLabel {
        Layout.fillWidth: true
        text: Texts.t("ui.light.frame.title")
        rule: true
    }
    FrameChoice {
        Layout.fillWidth: true
        // The chart is taken by the running camera.
        canChart: false
        ratio: section.look.frame_ratio ?? 0
        onChosen: ratio => section.change({ frame_ratio: ratio, frame_on: true })
    }
    LutSection {
        Layout.fillWidth: true
        onChanged: section.read()
    }
    KanteSectionLabel {
        Layout.fillWidth: true
        text: Texts.t("ui.light.checks")
        rule: true
    }
    KanteButton {
        objectName: "checksEdit"
        Layout.fillWidth: true
        Layout.preferredHeight: KanteStyle.unit(48)
        emphasis: KanteButton.Emphasis.Quiet
        text: Texts.t("ui.light.checks.edit")
        onClicked: section.owner.push("licht/ChecksPage", {})
    }

    Reread {
        page: section
        source: Shell
        ready: Shell.ready
        onReread: section.read()
    }
}
