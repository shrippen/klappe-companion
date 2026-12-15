import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"
import "../shell/data.js" as Data
import "views.js" as Views

// The module's section of the settings: all the camera page's gear offers, one below the other.
SectionCard {
    id: section

    // The settings page that shows it.
    property Item owner: null
    property var look: ({})

    title: Texts.t("ui.light.mode")

    function read() {
        section.look = Data.parse(Light.look()) ?? ({})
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
        choices: Views.offered(Views.TEMPLATES, section.look).map(v => ({ value: v, text: Texts.t("ui.light.template." + v) }))
        current: section.look[Views.templateKey(section.look)] ?? ""
        onChosen: value => section.change({ [Views.templateKey(section.look)]: value })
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

    Reread {
        page: section
        source: Light
        ready: Shell.ready
        onReread: section.read()
    }
}
