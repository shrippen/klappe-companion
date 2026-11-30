import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge

// Version and what the app is.
VfxPage {
    id: page

    title: tr("ui.about")

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        SectionCard {
            title: "Klappe Companion"

            QQC2.Label {
                Layout.fillWidth: true
                text: page.tr("ui.version") + " " + AppInfo.version
                color: KanteStyle.textColor
            }
            QQC2.Label {
                Layout.fillWidth: true
                text: page.tr("ui.about.text")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
        }
    }
}
