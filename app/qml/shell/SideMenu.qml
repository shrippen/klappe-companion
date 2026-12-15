import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge

// The side menu: the head as on the pages, the open project (a tap chooses another), the modules
// under it, a bar at the open one, and at the bottom, under the thumb, settings and about.
//
//   ┌──────────────┐
//   │ KLAPPE COMP… │
//   │ PROJEKT      │
//   │ Nachtfalter  │
//   │ WERKZEUGE    │
//   │▌VFX-Datenbl… │  ◄ open
//   │ Licht        │
//   │              │
//   │ Einstellungen│
//   │ Über   0.1.0 │
//   └──────────────┘
Kirigami.OverlayDrawer {
    id: menu

    // The entries of the module list (`id`, `title`) and the id of the open one.
    required property var modules
    property string currentId: ""
    // The open project's name, "" for "Kein Projekt".
    property string projectName: ""

    // How much of the page it covers at most: the rest is there to tap it away.
    readonly property real widestShare: 0.85

    signal projectChosen()
    signal moduleChosen(var entry)
    signal settingsChosen()
    signal aboutChosen()

    edge: Qt.application.layoutDirection === Qt.RightToLeft ? Qt.RightEdge : Qt.LeftEdge
    modal: true
    handleVisible: false
    width: Math.min(KanteStyle.unit(320), (parent?.width ?? 0) * menu.widestShare)
    padding: 0
    // Clear of the system's bars, as GlobalDrawer does: from Android 15 the app is drawn under them.
    leftPadding: menu.edge === Qt.LeftEdge ? (parent?.SafeArea.margins.left ?? 0) : 0
    rightPadding: menu.edge === Qt.RightEdge ? (parent?.SafeArea.margins.right ?? 0) : 0
    topPadding: parent?.SafeArea.margins.top ?? 0
    bottomPadding: parent?.SafeArea.margins.bottom ?? 0
    background: Rectangle { color: KanteStyle.backgroundColor }

    // A target as the project cards of the start page have it.
    component Entry: CutButton {
        id: entry

        property string text: ""
        property string meta: ""
        property bool current: false

        Layout.fillWidth: true
        implicitHeight: Math.max(56, KanteStyle.unit(56))
        accessibleName: entry.text
        edge: entry.current ? KanteStyle.primaryColor : "transparent"

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: KanteStyle.unit(14)
            anchors.rightMargin: KanteStyle.unit(14)

            Text {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: entry.text
                color: entry.current ? KanteStyle.strongTextColor : KanteStyle.textColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
            }
            Text {
                visible: entry.meta !== ""
                text: entry.meta
                color: KanteStyle.mutedTextColor
                font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
            }
        }
    }

    contentItem: ColumnLayout {
        spacing: 0

        KanteScope {
            target: menu.contentItem
            popup: menu
        }
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: KanteStyle.unit(48)
            color: KanteStyle.cardColor

            Text {
                anchors.fill: parent
                anchors.leftMargin: KanteStyle.unit(16)
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
                text: "Klappe Companion"
                color: KanteStyle.strongTextColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
            }
        }
        ColumnLayout {
            Layout.margins: KanteStyle.unit(16)
            spacing: KanteStyle.unit(8)

            KanteSectionLabel {
                Layout.fillWidth: true
                text: Texts.t("ui.home.project")
                rule: true
            }
            Entry {
                objectName: "menu-project"
                text: menu.projectName !== "" ? menu.projectName : Texts.t("ui.project.no_project")
                meta: Texts.t("ui.project.change")
                onClicked: menu.projectChosen()
            }
            KanteSectionLabel {
                Layout.fillWidth: true
                Layout.topMargin: KanteStyle.unit(8)
                text: Texts.t("ui.menu.modules")
                rule: true
            }
            Repeater {
                model: menu.modules

                Entry {
                    required property var modelData

                    objectName: "menu-" + modelData.id
                    text: Texts.t(modelData.title)
                    current: modelData.id === menu.currentId
                    onClicked: menu.moduleChosen(modelData)
                }
            }
            Item { Layout.fillHeight: true }
            Entry {
                objectName: "menu-settings"
                text: Texts.t("ui.settings.app")
                onClicked: menu.settingsChosen()
            }
            Entry {
                objectName: "menu-about"
                text: Texts.t("ui.about")
                meta: AppInfo.version
                onClicked: menu.aboutChosen()
            }
        }
    }
}
