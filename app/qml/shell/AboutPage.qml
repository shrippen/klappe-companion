import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// Version and what the app is.
ShellPage {
    id: page

    readonly property string licences: "https://github.com/shrippen/klappe-companion/tree/main/app/third_party"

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
                text: Texts.t("ui.about.licences.open")
                onClicked: Qt.openUrlExternally(page.licences)
            }
        }
    }
}
