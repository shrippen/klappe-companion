import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import "data.js" as Data

// LF-44: the project's lenses; a tap edits one, the button adds one.
ColumnLayout {
    id: list

    property var lenses: []

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    function load() {
        if (Vfx.ready) {
            list.lenses = Data.parse(Vfx.lensList()) ?? []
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

        label: list.tr("ui.lens.name")
        onChosen: name => {
            const id = Vfx.addLens(name)
            if (id !== "") {
                list.Kirigami.PageStack.push(Qt.resolvedUrl("LensPage.qml"), { lensId: id })
            }
        }
    }

    KanteEmptyState {
        visible: list.lenses.length === 0
        Layout.fillWidth: true
        title: list.tr("ui.lens.none")
        text: list.tr("ui.lens.none_hint")
    }
    Repeater {
        model: list.lenses

        CutButton {
            id: item

            required property var modelData

            Layout.fillWidth: true
            implicitHeight: KanteStyle.unit(56)
            accessibleName: modelData.name
            onClicked: list.Kirigami.PageStack.push(Qt.resolvedUrl("LensPage.qml"), { lensId: modelData.id })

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
                    text: item.modelData.focal_mm !== null
                        ? Data.fill(list.tr("ui.lens.summary"), [Data.parse(Vfx.numberText(item.modelData.focal_mm)), item.modelData.optics_text])
                        : item.modelData.optics_text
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
        text: "+ " + list.tr("ui.lens.add")
        onClicked: {
            naming.name = ""
            naming.open()
        }
    }
}
