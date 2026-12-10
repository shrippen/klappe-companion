import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import "data.js" as Data

// LF-04: the start page of the app. On top "Weiter: <Projekt> · <Drehtag>" with the module's tile
// (one tap opens that day's takes), below the projects (last used first) and "Neues Projekt"; at
// the bottom the thumb bar with the module's actions for the same day. A project opens its
// module's page of it. A device without a project shows only "Neues Projekt". It has its own head with the menu, so it does not inherit ShellPage.
Kirigami.Page {
    id: home

    // What the bridge's `homeView` gave: `{resume, projects}`.
    property var view: ({ resume: null, projects: [], unreadable: [] })
    // The projects of one name that can be joined (LF-05).
    property var offers: []
    readonly property var resume: home.view.resume
    readonly property bool empty: home.view.projects.length === 0
    // The module that opens a project and a day: its entry in the window's module list (one so
    // far; its `projectPage` and `dayPage` are pages under app/qml).
    // Empty until the page has a window.
    readonly property var module: home.Window.window ? home.Window.window.modules[0] : ({ title: "", projectPage: "", dayPage: "" })

    // The modules that need no project: a tile each, also before the first project.
    readonly property var tools: (home.Window.window?.modules ?? []).filter(m => m.homePage)

    function refresh() {
        home.view = Data.parse(Shell.homeView()) ?? { resume: null, projects: [], unreadable: [] }
        home.offers = Data.parse(Shell.joinOffers()) ?? []
    }

    // The days of a project open on the take screen, which belongs to the current project.
    // `wish`: what the page does then (an action of the module), "" for nothing more.
    function openDay(projectId, dayId, wish) {
        const what = "push:" + home.module.dayPage
        home.Window.window.timing?.begin(what)
        const opened = Shell.openDay(projectId, dayId)
        home.Window.window.timing?.lap(what, "bridge")
        if (opened) {
            home.Window.window.pages.open(home, home.module.dayPage, { dayId: dayId, projectId: projectId, wish: wish ?? "" })
            return
        }
        home.Window.window.timing?.cancel(what)
    }

    function resumeDay(wish) {
        home.openDay(home.resume.project_id, home.resume.day_id, wish)
    }

    function openProject(projectId) {
        const what = "push:" + home.module.projectPage
        home.Window.window.timing?.begin(what)
        const opened = Shell.openProject(projectId)
        home.Window.window.timing?.lap(what, "bridge")
        if (opened) {
            home.Window.window.pages.open(home, home.module.projectPage, { projectId: projectId })
            return
        }
        home.Window.window.timing?.cancel(what)
    }

    title: Texts.t(home.module.title)
    padding: 0
    globalToolBarStyle: Kirigami.ApplicationHeaderStyle.None
    background: Rectangle { color: KanteStyle.backgroundColor }
    // Shallow: a page sliding in is not swept (NF-08, 2.2 s -> 0.62 s on the Pixel 4).
    property Item kanteScope: KanteScope { target: home; shallow: true }

    Reread {
        page: home
        source: Shell
        ready: Shell.ready
        onReread: home.refresh()
    }

    AddDialog {
        id: projectAdd

        label: Texts.t("ui.project.name")
        add: name => Shell.addProject(name)
        onDone: id => home.openProject(id)
    }

    component ToolTiles: KanteBento {
        id: tiles

        minCellHeight: KanteStyle.unit(72)

        Repeater {
            model: home.tools

            KanteBentoTile {
                required property var modelData

                objectName: "toolTile"
                key: modelData.id
                columnSpan: 2
                text: Texts.t(modelData.title)
                onClicked: home.Window.window.showModule(modelData)
            }
        }
    }

    // An action of the module's entry, null for none.
    component ThumbAction: QQC2.Action {
        required property var entry

        text: entry ? Texts.t(entry.text) : ""
        onTriggered: home.resumeDay(entry.wish)
    }
    ThumbAction { id: startAction; entry: home.module.actions?.start ?? null }
    ThumbAction { id: mainAction; entry: home.module.actions?.main ?? null }
    ThumbAction { id: endAction; entry: home.module.actions?.end ?? null }

    footer: KanteThumbBar {
        objectName: "thumbBar"
        visible: home.resume !== null
        startAction: startAction.entry ? startAction : null
        mainAction: mainAction.entry ? mainAction : null
        endAction: endAction.entry ? endAction : null
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // The head: the menu and the module's name.
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: KanteStyle.unit(48)
            color: KanteStyle.cardColor

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: KanteStyle.unit(4)
                anchors.rightMargin: KanteStyle.unit(14)
                spacing: 0

                CutButton {
                    implicitWidth: KanteStyle.unit(48)
                    Layout.fillHeight: true
                    color: "transparent"
                    accessibleName: Texts.t("ui.menu")
                    onClicked: home.Window.window.globalDrawer.open()

                    Column {
                        anchors.centerIn: parent
                        spacing: KanteStyle.unit(4)

                        Repeater {
                            model: 3

                            Rectangle { width: KanteStyle.unit(20); height: KanteStyle.unit(3); color: KanteStyle.textColor }
                        }
                    }
                }
                Text {
                    Layout.fillWidth: true
                    Layout.leftMargin: KanteStyle.unit(10)
                    elide: Text.ElideRight
                    text: Texts.t(home.module.title)
                    color: KanteStyle.strongTextColor
                    font: KanteStyle.labelFont()
                }
            }
        }

        SyncStatus {
            Layout.fillWidth: true
            page: home
        }

        // Project documents that could not be read; they stay on the device untouched.
        Rectangle {
            visible: home.view.unreadable.length > 0
            Layout.fillWidth: true
            implicitHeight: notice.implicitHeight + 2 * KanteStyle.unit(12)
            color: KanteStyle.tint2Color

            Text {
                id: notice

                anchors.fill: parent
                anchors.margins: KanteStyle.unit(12)
                wrapMode: Text.Wrap
                text: Data.fill(Texts.t("ui.home.unreadable"), [home.view.unreadable.join(", ")])
                color: KanteStyle.warningColor
                font: KanteStyle.defaultFont
            }
        }

        ToolTiles {
            visible: home.empty
            Layout.fillWidth: true
            Layout.margins: KanteStyle.unit(16)
        }
        KanteEmptyState {
            visible: home.empty
            Layout.fillWidth: true
            Layout.fillHeight: true
            title: Texts.t("ui.project.none")
            text: Texts.t("ui.project.none_hint")

            KanteButton {
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                text: Texts.t("ui.project.add")
                onClicked: projectAdd.ask()
            }
        }

        Flickable {
            visible: !home.empty
            Layout.fillWidth: true
            Layout.fillHeight: true
            contentHeight: list.implicitHeight + 2 * KanteStyle.unit(16)
            clip: true

            ColumnLayout {
                id: list

                x: KanteStyle.unit(16)
                y: KanteStyle.unit(16)
                width: parent.width - 2 * KanteStyle.unit(16)
                spacing: KanteStyle.unit(8)

                // "Weiter": the project and the day used last, one tile per module.
                KanteSectionLabel {
                    objectName: "resumeLabel"
                    visible: home.resume !== null
                    Layout.fillWidth: true
                    text: home.resume ? Data.fill(Texts.t("ui.home.resume"), [home.resume.project, home.resume.day]) : ""
                }
                KanteBento {
                    visible: home.resume !== null
                    Layout.fillWidth: true

                    KanteBentoTile {
                        objectName: "moduleTile"
                        key: home.module.id ?? ""
                        columnSpan: 2
                        text: Texts.t(home.module.title)
                        readonly property var counts: home.resume?.tile ?? null
                        figure: counts ? String(counts.takes) : ""
                        unit: counts ? Texts.t("ui.home.takes") : ""
                        hint: counts && counts.open > 0 ? Data.fill(Texts.t("ui.home.open"), [counts.open]) : ""
                        tier: hint !== "" ? KanteBentoTile.Tier.Check : KanteBentoTile.Tier.None
                        onClicked: home.resumeDay("")
                    }
                }

                ToolTiles { Layout.fillWidth: true }

                KanteSectionLabel {
                    Layout.fillWidth: true
                    Layout.topMargin: KanteStyle.unit(8)
                    text: Texts.t("ui.home.projects")
                    rule: true
                }
                Repeater {
                    model: home.view.projects

                    CutButton {
                        id: item

                        required property var modelData

                        Layout.fillWidth: true
                        implicitHeight: KanteStyle.unit(56)
                        accessibleName: modelData.name
                        onClicked: home.openProject(modelData.id)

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
                                text: item.modelData.days.length > 0 ? item.modelData.days[0].name : ""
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
                    // One main action: the thumb bar's, if it is there.
                    emphasis: home.resume ? KanteButton.Emphasis.Quiet : KanteButton.Emphasis.Primary
                    text: "+ " + Texts.t("ui.project.add")
                    onClicked: projectAdd.ask()
                }
                JoinOffers {
                    Layout.fillWidth: true
                    kind: "project"
                    offers: home.offers
                    candidates: home.view.projects.map(p => ({ id: p.id, label: p.name + " · " + Data.fill(Texts.t("ui.join.size"), [p.days.length, p.takes]) }))
                }
            }
        }
    }
}
