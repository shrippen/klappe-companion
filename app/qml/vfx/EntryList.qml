import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// The list behind the project's filters and lenses: a row per entry, a tap opens its page, the
// button asks the user to add one. The user of this gives what differs: the call that reads the
// entries (`read`, JSON), the text of the row (`rowText`), the page and the name of its id
// property, and the texts of the empty list and the add button.
ColumnLayout {
    id: list

    property var entries: []
    // Returns the entries as JSON.
    property var read: () => "[]"
    // Returns the muted text at the end of a row for one entry.
    property var rowText: entry => ""
    property string emptyTitle: ""
    property string emptyText: ""
    property string addText: ""
    // The page of an entry, as ShellPage.push names it: "vfx/LensPage".
    property string page
    property string idName: ""

    // The add button was clicked.
    signal addRequested()

    function load() {
        if (Shell.ready) {
            list.entries = Data.parse(list.read()) ?? []
        }
    }

    // Opens the page of the entry with this id.
    function open(id) {
        const props = {}
        props[list.idName] = id
        list.Window.window.pages.open(list, list.page, props)
    }

    spacing: KanteStyle.unit(6)

    Reread {
        page: list
        source: Shell
        ready: Shell.ready
        onReread: list.load()
    }

    KanteEmptyState {
        visible: list.entries.length === 0
        Layout.fillWidth: true
        title: list.emptyTitle
        text: list.emptyText
    }
    Repeater {
        model: list.entries

        CutButton {
            id: item

            required property var modelData

            Layout.fillWidth: true
            implicitHeight: KanteStyle.unit(56)
            accessibleName: modelData.name
            onClicked: list.open(modelData.id)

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
                    text: list.rowText(item.modelData)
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
        text: "+ " + list.addText
        onClicked: list.addRequested()
    }
}
