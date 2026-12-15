import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// Version and what the app is.
ShellPage {
    id: page

    title: Texts.t("ui.about")

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        SectionCard {
            title: "Klappe Companion"

            QQC2.Label {
                Layout.fillWidth: true
                text: Texts.t("ui.version") + " " + AppInfo.version
                color: KanteStyle.textColor
            }
            QQC2.Label {
                Layout.fillWidth: true
                text: Texts.t("ui.about.text")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
        }

        SectionCard {
            title: Texts.t("ui.about.licences")

            QQC2.Label {
                Layout.fillWidth: true
                text: Texts.t("ui.about.licences.text")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
            KanteButton {
                objectName: "licenceTexts"
                text: Texts.t("ui.about.licences.texts")
                onClicked: page.push("LicencePage", {})
            }
        }
    }
}
