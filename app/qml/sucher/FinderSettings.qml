import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"

// The module's section of the settings: the project's camera and what the line under a still says.
SectionCard {
    id: section

    // The settings page that shows it.
    property Item owner: null

    title: Texts.t("ui.sucher.format")

    FormatChoice { Layout.fillWidth: true }
    KanteSectionLabel {
        Layout.fillWidth: true
        text: Texts.t("ui.sucher.foot")
        rule: true
    }
    FootChoice { Layout.fillWidth: true }
}
