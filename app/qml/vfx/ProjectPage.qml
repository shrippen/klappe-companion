import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// LF-04: one project. Its days (newest first) and "Neuer Drehtag"; rename and delete the project.
// The project is the current one while this page is open.
VfxPage {
    id: page

    required property string projectId
    // The project as the bridge's `homeView` lists it, null once it is gone.
    property var project: null
    // The days of one name that can be joined (LF-05).
    property var offers: []

    // The page is kept: what the last project's join left must not show on the next.
    onOpenedChanged: {
        if (!page.opened) {
            joins.reset()
        }
    }

    title: project ? project.name : ""

    onReload: {
        const home = Data.parse(Shell.homeView())
        page.project = home ? home.projects.find(p => p.id === page.projectId) ?? null : null
        page.offers = Data.parse(Shell.joinOffers()) ?? []
        if (page.project === null && page.opened) {
            page.leave()
        }
    }

    // PageCache draws the kept page once with the first project of the list (the session's
    // current one at start), so its days are built before the first tap (NF-08).
    function warm() {
        const home = Data.parse(Shell.homeView())
        if (!home || home.projects.length === 0) {
            return
        }
        page.projectId = home.projects[0].id
        page.reload()
    }

    function openDay(dayId) {
        const what = "push:vfx/StartPage"
        page.Window.window.timing?.begin(what)
        const opened = Shell.openDay(page.projectId, dayId)
        page.Window.window.timing?.lap(what, "bridge")
        if (opened) {
            page.push("StartPage", { dayId: dayId, projectId: page.projectId })
            return
        }
        page.Window.window.timing?.cancel(what)
    }

    AddDialog {
        id: dayAdd

        label: Texts.t("ui.day.name")
        propose: () => Vfx.dayProposal()
        add: name => Vfx.addDay(name)
        onDone: id => page.openDay(id)
    }
    // A name that another project has is not taken: that one is offered, as on creating.
    AddDialog {
        id: renaming

        label: Texts.t("ui.project.name")
        propose: () => JSON.stringify(page.project ? page.project.name : "")
        add: name => Shell.renameProject(page.projectId, name)
        onDone: id => {
            if (id === page.projectId) {
                return
            }
            const what = "push:vfx/ProjectPage"
            page.Window.window.timing?.begin(what)
            const opened = Shell.openProject(id)
            page.Window.window.timing?.lap(what, "bridge")
            if (opened) {
                page.push("ProjectPage", { projectId: id })
                return
            }
            page.Window.window.timing?.cancel(what)
        }
    }
    ConfirmDialog {
        id: removal

        question: Data.fill(Texts.t("ui.project.delete_ask"), [page.project ? page.project.name : ""])
        onAccepted: Shell.removeProject(page.projectId)
    }

    ColumnLayout {
        spacing: KanteStyle.unit(8)

        KanteSectionLabel {
            Layout.fillWidth: true
            text: Texts.t("ui.home.days")
            rule: true
        }
        Text {
            visible: page.project !== null && page.project.days.length === 0
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.start.empty")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
        }
        Repeater {
            model: page.project ? page.project.days : []

            CutButton {
                id: item

                required property var modelData

                Layout.fillWidth: true
                implicitHeight: KanteStyle.unit(56)
                accessibleName: modelData.name
                onClicked: page.openDay(modelData.id)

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
                        objectName: "dayClose"
                        visible: item.modelData.close.state !== "never"
                        text: item.modelData.close.state === "changed" ? "!" : "✓"
                        color: item.modelData.close.state === "changed" ? KanteStyle.warningColor : KanteStyle.positiveTextColor
                        font: KanteStyle.labelFont()
                        Accessible.name: item.modelData.close.text
                    }
                    Text {
                        text: item.modelData.date
                        color: KanteStyle.mutedTextColor
                        font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                    }
                }
            }
        }
        KanteButton {
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(52)
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Primary
            text: "+ " + Texts.t("ui.day.new")
            onClicked: dayAdd.ask()
        }
        JoinOffers {
            id: joins

            Layout.fillWidth: true
            kind: "day"
            join: pair => page.Window.window.modules.find(m => m.id === "vfx").joinDays(pair)
            project: page.projectId
            offers: page.offers
            candidates: page.project ? page.project.days.map(d => ({ id: d.id, label: d.name + " · " + d.date })) : []
        }

        KanteSectionLabel {
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(16)
            text: Texts.t("ui.project")
            rule: true
        }
        KanteButton {
            objectName: "projectSettings"
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(52)
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Quiet
            text: Texts.t("ui.project.settings")
            onClicked: page.push("shell/ProjectSettingsPage", {})
        }
        KanteButton {
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(52)
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Quiet
            text: Texts.t("ui.project.rename")
            onClicked: renaming.ask()
        }
        KanteButton {
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(52)
            size: KanteButton.Size.Large
            destructive: true
            emphasis: KanteButton.Emphasis.Quiet
            text: Texts.t("ui.project.delete")
            onClicked: removal.open()
        }
    }
}
