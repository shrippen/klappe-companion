import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import "data.js" as Data

// LF-04: the start page of the app. On top the project every module works in (a tap opens its
// page, "Wechseln" the choice, "Kein Projekt" too), under it the modules' tiles: the VFX tile opens
// the open project's day used last, the tools open their own page; at the bottom the thumb bar
// with the actions of the module used last (VFX: for the same day). A device without a project shows only
// "Neues Projekt". It has its own head with the menu, so it does not inherit ShellPage.
//
//   ┌─────────────────────────┐
//   │ ≡  KLAPPE COMPANION     │
//   │ PROJEKT                 │
//   │ Nachtfalter  [Wechseln] │
//   │ ┌─────────┐ ┌─────────┐ │
//   │ │ VFX  12 │ │ Licht   │ │
//   │ └─────────┘ └─────────┘ │
//   │ [Foto] [Take] [Notiz]   │
//   └─────────────────────────┘
Kirigami.Page {
    id: home

    // A screen reader reads it only while it is in sight, not with a page above it.
    readonly property bool readOut: Kirigami.ColumnView.inViewport && !home.Window.window?.pageLayer?.page
    Accessible.ignored: !home.readOut

    // What the bridge's `homeView` gave: `{resume, projects}`.
    property var view: ({ open: null, resume: null, projects: [], unreadable: [], unmoved: [] })
    readonly property var resume: home.view.resume
    readonly property bool empty: home.view.projects.length === 0
    // The open project's entry of the list, null for "Kein Projekt".
    readonly property var open: home.view.projects.find(p => p.id === home.view.open) ?? null
    // The module of the projects: its entry in the window's module list (one so far). Empty until
    // the page has a window.
    readonly property var module: home.Window.window ? home.Window.window.modules[0] : ({ title: "" })

    // The thumb bar's: the module used last, or the first while there is nothing to do in that one.
    readonly property var barModule: {
        const last = (home.Window.window?.modules ?? []).find(m => m.id === home.Window.window.lastModule)
        return last && (home.open || !last.needsProject) ? last : home.module
    }

    // The modules that need no project: a tile each, also before the first project.
    readonly property var tools: (home.Window.window?.modules ?? []).filter(m => m.homePage)

    function refresh() {
        home.view = Data.parse(Shell.homeView()) ?? { open: null, resume: null, projects: [], unreadable: [], unmoved: [] }
    }

    function choose() {
        home.Window.window.showPage("shell/ProjectChoicePage", {})
    }

    // The module's tile: the day used last, else the project's days, else the choice.
    function openModule() {
        if (home.resume) {
            home.resumeDay("")
        } else if (home.open) {
            home.Window.window.openProject(home.open.id)
        } else {
            home.choose()
        }
    }

    function resumeDay(wish) {
        home.Window.window.openDay(home.resume.project_id, home.resume.day_id, wish)
    }

    title: "Klappe Companion"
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

    ProjectAdd {
        id: projectAdd

        onDone: id => home.Window.window.openProject(id)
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

    // An action of the module's entry, null for none or while not offered (asked again with `view`).
    function offered(action) {
        return home.view && action && (action.offered?.() ?? true) ? action : null
    }
    component ThumbAction: QQC2.Action {
        required property var entry

        text: entry ? Texts.t(entry.text) : ""
        onTriggered: entry.page ? home.Window.window.runAction(home.barModule, entry) : home.resumeDay(entry.wish)
    }
    ThumbAction { id: startAction; entry: home.offered(home.barModule.actions?.start) }
    ThumbAction { id: mainAction; entry: home.offered(home.barModule.actions?.main) }
    ThumbAction { id: endAction; entry: home.offered(home.barModule.actions?.end) }

    footer: KanteThumbBar {
        objectName: "thumbBar"
        // VFX needs a day to go on with.
        visible: home.resume !== null || (home.barModule.homePage ?? "") !== ""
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
                    text: home.title
                    color: KanteStyle.strongTextColor
                    font: KanteStyle.labelFont()
                }
            }
        }

        SyncStatus {
            Layout.fillWidth: true
            page: home
        }

        // Project documents that could not be read or not be moved yet; they stay on the device
        // untouched.
        Repeater {
            model: [
                { text: "ui.home.unreadable", names: home.view.unreadable },
                { text: "ui.home.unmoved", names: home.view.unmoved }
            ].filter(n => n.names.length > 0)

            Rectangle {
                id: box

                required property var modelData

                objectName: "homeNotice"
                Layout.fillWidth: true
                implicitHeight: notice.implicitHeight + 2 * KanteStyle.unit(12)
                color: KanteStyle.tint2Color

                Text {
                    id: notice

                    anchors.fill: parent
                    anchors.margins: KanteStyle.unit(12)
                    wrapMode: Text.Wrap
                    text: Data.fill(Texts.t(box.modelData.text), [box.modelData.names.join(", ")])
                    color: KanteStyle.warningColor
                    font: KanteStyle.defaultFont
                }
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
                onClicked: projectAdd.askNew()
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

                KanteSectionLabel {
                    Layout.fillWidth: true
                    text: Texts.t("ui.home.project")
                    rule: true
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(8)

                    CutButton {
                        id: project

                        objectName: "openProject"
                        Layout.fillWidth: true
                        implicitHeight: KanteStyle.unit(56)
                        accessibleName: name.text
                        onClicked: home.open ? home.Window.window.openProject(home.open.id) : home.choose()

                        Text {
                            id: name

                            anchors.fill: parent
                            anchors.leftMargin: KanteStyle.unit(14)
                            anchors.rightMargin: KanteStyle.unit(14)
                            verticalAlignment: Text.AlignVCenter
                            elide: Text.ElideRight
                            text: home.open ? home.open.name : Texts.t("ui.project.no_project")
                            color: home.open ? KanteStyle.strongTextColor : KanteStyle.mutedTextColor
                            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
                        }
                    }
                    KanteButton {
                        objectName: "changeProject"
                        Layout.preferredHeight: KanteStyle.unit(56)
                        emphasis: KanteButton.Emphasis.Quiet
                        text: Texts.t("ui.project.change")
                        onClicked: home.choose()
                    }
                }

                // "Weiter": the open project's day used last, one tile per module.
                KanteSectionLabel {
                    objectName: "resumeLabel"
                    visible: home.resume !== null
                    Layout.fillWidth: true
                    Layout.topMargin: KanteStyle.unit(8)
                    text: home.resume ? Data.fill(Texts.t("ui.home.resume"), [home.resume.project, home.resume.day]) : ""
                }
                KanteBento {
                    Layout.fillWidth: true
                    Layout.topMargin: home.resume ? 0 : KanteStyle.unit(8)

                    KanteBentoTile {
                        objectName: "moduleTile"
                        key: home.module.id ?? ""
                        columnSpan: 2
                        text: Texts.t(home.module.title)
                        readonly property var counts: home.resume?.tile ?? null
                        figure: counts ? String(counts.takes) : ""
                        unit: counts ? Texts.t("ui.home.takes") : ""
                        hint: {
                            if (counts) {
                                return counts.open > 0 ? Data.fill(Texts.t("ui.home.open"), [counts.open]) : ""
                            }
                            return home.open ? (home.resume ? "" : Texts.t("ui.home.no_day")) : Texts.t("ui.home.choose_project")
                        }
                        tier: counts && counts.open > 0 ? KanteBentoTile.Tier.Check : KanteBentoTile.Tier.None
                        onClicked: home.openModule()
                    }
                }

                ToolTiles { Layout.fillWidth: true }
            }
        }
    }
}
