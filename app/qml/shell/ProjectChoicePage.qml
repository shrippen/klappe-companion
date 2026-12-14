import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// The project every module works in, or "Kein Projekt": opened from the start page and the side
// menu. A tap opens it for all modules and goes back to the start page; it stays open after a
// restart.
//
//   ┌──────────────────────┐
//   │ ‹ Projekt wählen     │
//   │▌Nachtfalter    DT02  │  ◄ open
//   │ Wartburg       DT01  │
//   │ Kein Projekt         │
//   │ + Neues Projekt      │
//   └──────────────────────┘
ShellPage {
    id: page

    objectName: "projectChoicePage"

    // What the bridge's `homeView` gave: `{open, projects}`.
    property var view: ({ open: null, projects: [] })
    property var offers: []

    title: Texts.t("ui.project.choose")

    onReload: {
        page.view = Data.parse(Shell.homeView()) ?? { open: null, projects: [] }
        page.offers = Data.parse(Shell.joinOffers()) ?? []
    }

    function choose(projectId) {
        const done = projectId === "" ? Shell.closeProject() : Shell.openProject(projectId)
        // Back to the start page: a page of the project left would write into the new one.
        if (done) {
            const stack = page.Window.window.pageStack
            stack.pop(stack.get(0))
        }
    }

    AddDialog {
        id: projectAdd

        label: Texts.t("ui.project.name")
        add: name => Shell.addProject(name)
        onDone: id => page.choose(id)
    }

    component Choice: CutButton {
        id: choice

        property string text: ""
        property string meta: ""
        property bool current: false

        Layout.fillWidth: true
        implicitHeight: KanteStyle.unit(56)
        accessibleName: choice.text
        edge: choice.current ? KanteStyle.primaryColor : "transparent"

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: KanteStyle.unit(14)
            anchors.rightMargin: KanteStyle.unit(14)

            Text {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: choice.text
                color: choice.current ? KanteStyle.strongTextColor : KanteStyle.textColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
            }
            Text {
                visible: choice.meta !== ""
                text: choice.meta
                color: KanteStyle.mutedTextColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            }
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(8)

        Repeater {
            model: page.view.projects

            Choice {
                required property var modelData

                objectName: "projectChoice"
                text: modelData.name
                meta: modelData.days.length > 0 ? modelData.days[0].name : ""
                current: modelData.id === page.view.open
                onClicked: page.choose(modelData.id)
            }
        }
        Choice {
            objectName: "noProjectChoice"
            text: Texts.t("ui.project.no_project")
            current: page.view.open === null
            onClicked: page.choose("")
        }
        KanteButton {
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(52)
            size: KanteButton.Size.Large
            text: "+ " + Texts.t("ui.project.add")
            onClicked: projectAdd.ask()
        }
        JoinOffers {
            Layout.fillWidth: true
            kind: "project"
            offers: page.offers
            candidates: page.view.projects.map(p => ({ id: p.id, label: p.name + " · " + Data.fill(Texts.t("ui.join.size"), [p.days.length, p.takes]) }))
        }
    }
}
