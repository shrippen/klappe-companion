import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// "New project": its name, and the project whose settings it takes as a copy (owner, 15.12.2026).
// The choice is there only when there is a project to take from.
AddDialog {
    id: root

    // The projects to take from: `{id, name}`.
    property var projects: []
    property string from: ""

    label: Texts.t("ui.project.name")
    add: name => Shell.addProject(name, root.from)
    extra: root.projects.length > 0 ? source : null

    // Each new project starts with the standard, not with what was chosen for the one before.
    function askNew() {
        root.projects = Data.parse(Shell.homeView())?.projects ?? []
        root.from = ""
        root.ask()
    }

    Component {
        id: source

        ColumnLayout {
            spacing: KanteStyle.unit(4)

            QQC2.Label {
                Layout.fillWidth: true
                text: Texts.t("ui.project.copy")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
            KanteComboBox {
                objectName: "projectCopyFrom"
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                Accessible.name: Texts.t("ui.project.copy")
                model: [{ id: "", name: Texts.t("ui.project.copy.none") }].concat(root.projects)
                textRole: "name"
                currentIndex: Math.max(0, model.findIndex(p => p.id === root.from))
                onActivated: index => root.from = model[index].id
            }
        }
    }
}
