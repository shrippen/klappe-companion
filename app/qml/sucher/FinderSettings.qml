import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../licht"
import "../shell"
import "../shell/data.js" as Data

// The module's section of the settings: the project's camera and lenses, the frame lines and the LUT over the
// picture (the Sucher's own, apart from Licht's), and what the line under a still says.
SectionCard {
    id: section

    // The settings page that shows it.
    property Item owner: null

    property real ratio: 0

    title: Texts.t("ui.sucher.format")

    function read() {
        section.ratio = (Data.parse(Sucher.look()) ?? {}).frame_ratio ?? 0
    }

    FormatChoice { Layout.fillWidth: true }
    KanteSectionLabel {
        Layout.fillWidth: true
        text: Texts.t("ui.sucher.lens")
        rule: true
    }
    LensChoice { Layout.fillWidth: true }
    KanteSectionLabel {
        Layout.fillWidth: true
        text: Texts.t("ui.light.frame.title")
        rule: true
    }
    FrameChoice {
        Layout.fillWidth: true
        // The chart is Licht's.
        canChart: false
        ratio: section.ratio
        onChosen: ratio => {
            // Read anew: the LUTs below write the look too.
            const look = Object.assign(Data.parse(Sucher.look()) ?? {}, { frame_ratio: ratio, frame_on: true })
            if (Sucher.setLook(JSON.stringify(look))) {
                section.read()
            }
        }
    }
    LutSection {
        Layout.fillWidth: true
        keeper: Sucher
    }
    KanteSectionLabel {
        Layout.fillWidth: true
        text: Texts.t("ui.sucher.foot")
        rule: true
    }
    FootChoice { Layout.fillWidth: true }

    Reread {
        page: section
        source: Sucher
        ready: Shell.ready
        onReread: section.read()
    }
}
