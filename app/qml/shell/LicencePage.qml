import QtQuick
import QtQuick.Controls as QQC2
import Kante
import Companion.Bridge
import "data.js" as Data

// The licence texts the app carries: their names, and behind each the text, in paragraphs, as some
// are longer than one label can draw.
ShellPage {
    id: page

    // Empty: the list of names.
    property string name: ""
    // The parts of this version and where each comes from.
    readonly property string sources: `https://github.com/shrippen/klappe-companion/tree/v${AppInfo.version}/app/third_party`

    title: page.name !== "" ? page.name : Texts.t("ui.about.licences")

    ListView {
        id: list

        // Delegates are as wide as the page less its margins.
        readonly property real room: width - leftMargin - rightMargin

        objectName: "licenceText"
        model: Data.parse(page.name !== "" ? AppInfo.licenceText(page.name) : AppInfo.licences()) ?? []
        leftMargin: KanteStyle.unit(12)
        rightMargin: KanteStyle.unit(12)
        topMargin: KanteStyle.unit(12)
        bottomMargin: KanteStyle.unit(12)
        spacing: page.name !== "" ? KanteStyle.unit(8) : 0
        delegate: page.name !== "" ? paragraph : entry
        footer: page.name !== "" ? null : link
    }

    Component {
        id: entry

        KanteButton {
            required property string modelData

            objectName: "licence"
            width: list.room
            height: Math.max(implicitHeight, KanteStyle.unit(48))
            emphasis: KanteButton.Emphasis.Quiet
            text: modelData
            onClicked: page.push("LicencePage", { name: modelData })
        }
    }
    Component {
        id: link

        KanteButton {
            width: list.room
            height: Math.max(implicitHeight, KanteStyle.unit(48))
            text: Texts.t("ui.about.licences.open")
            onClicked: Qt.openUrlExternally(page.sources)
        }
    }
    Component {
        id: paragraph

        QQC2.Label {
            required property string modelData

            width: list.room
            text: modelData
            textFormat: Text.PlainText
            color: KanteStyle.textColor
            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize * 0.8, false)
            wrapMode: Text.Wrap
        }
    }
}
