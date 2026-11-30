import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import "data.js" as Data

// LF-48: the project's filters; a tap edits one, the button adds one.
ColumnLayout {
    id: list

    property var filters: []

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    function load() {
        if (Vfx.ready) {
            list.filters = Data.parse(Vfx.filterList()) ?? []
        }
    }

    spacing: KanteStyle.unit(6)
    Component.onCompleted: load()

    Connections {
        target: Vfx
        function onRevisionChanged() {
            list.load()
        }
    }
    Connections {
        target: Texts
        function onLanguageChanged() {
            list.load()
        }
    }

    NameDialog {
        id: naming

        label: list.tr("ui.filter.name")
        onChosen: name => {
            const id = Vfx.addFilter(name)
            if (id !== "") {
                list.Kirigami.PageStack.push(Qt.resolvedUrl("FilterPage.qml"), { filterId: id })
            }
        }
    }

    KanteEmptyState {
        visible: list.filters.length === 0
        Layout.fillWidth: true
        title: list.tr("ui.filter.none")
        text: list.tr("ui.filter.none_hint")
    }
    Repeater {
        model: list.filters

        CutButton {
            id: item

            required property var modelData

            Layout.fillWidth: true
            implicitHeight: KanteStyle.unit(56)
            accessibleName: modelData.name
            onClicked: list.Kirigami.PageStack.push(Qt.resolvedUrl("FilterPage.qml"), { filterId: modelData.id })

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: KanteStyle.unit(14)
                anchors.rightMargin: KanteStyle.unit(14)

                Text {
                    Layout.fillWidth: true
                    elide: Text.ElideRight
                    text: item.modelData.name
                    color: KanteStyle.strongTextColor
                    font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
                }
                Text {
                    Layout.maximumWidth: item.width / 2
                    elide: Text.ElideRight
                    text: item.modelData.strengths.length > 0
                        ? item.modelData.strengths.join(" ")
                        : list.tr("ui.filter.without_strength")
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
                }
            }
        }
    }
    KanteButton {
        Layout.fillWidth: true
        Layout.preferredHeight: KanteStyle.unit(52)
        size: KanteButton.Size.Large
        emphasis: KanteButton.Emphasis.Data
        text: "+ " + list.tr("ui.filter.add")
        onClicked: {
            naming.name = ""
            naming.open()
        }
    }
}
