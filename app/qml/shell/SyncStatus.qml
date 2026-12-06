import QtQuick
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import "data.js" as Data

// LF-75: a slim line under a page's head with the state of the sync of the project shown: when
// it last ran, that changes wait, or that it never ran. A tap syncs, or opens the account settings without an account. Not there without a Klappe
// link. The words say it; the colour only adds to it.
Item {
    id: status

    objectName: "syncStatus"

    // The page it sits on: it reads again only while the page is visible.
    required property Item page
    // What the bridge's `syncStatus` gave: `{linked, last, waiting}`.
    property var view: ({ linked: false, last: "", waiting: false })
    readonly property bool waiting: status.view.waiting && !Shell.syncing

    function refresh() {
        status.view = Data.parse(Shell.syncStatus()) ?? { linked: false, last: "", waiting: false }
    }

    function line() {
        if (Shell.syncing) {
            return Texts.t("ui.klappe.syncing")
        }
        if (status.view.last === "") {
            return Texts.t("ui.sync.never")
        }
        if (status.view.waiting) {
            return Texts.t("ui.sync.waiting")
        }
        return Data.fill(Texts.t("ui.sync.last"), [status.view.last])
    }

    visible: status.view.linked
    // The whole line is the tap target.
    implicitHeight: status.visible ? KanteStyle.heightLarge : 0
    Accessible.role: Accessible.Button
    Accessible.name: status.line()
    Accessible.onPressAction: status.sync()

    // Without an account there is nothing to sync: the tap opens the account settings.
    function sync() {
        if (Shell.startSyncKey() === "") {
            status.page.Kirigami.PageStack.push(Qt.resolvedUrl("AccountPage.qml"), {})
            return
        }
        status.Window.window.syncNow()
    }

    Reread {
        page: status.page
        source: Shell
        ready: Shell.ready
        onReread: status.refresh()
    }
    // The end of a sync: its record is made before `syncing` falls.
    Connections {
        target: Shell
        function onSyncingChanged() {
            status.refresh()
        }
    }

    Rectangle {
        anchors.fill: parent
        color: KanteStyle.cardColor
    }
    Rectangle {
        width: KanteStyle.edgeWidth
        height: parent.height
        color: status.waiting ? KanteStyle.warningColor : "transparent"
    }
    Text {
        anchors.verticalCenter: parent.verticalCenter
        x: KanteStyle.heightSmall / 2
        width: parent.width - KanteStyle.heightSmall
        elide: Text.ElideRight
        text: status.line()
        color: status.waiting ? KanteStyle.strongTextColor : KanteStyle.mutedTextColor
        font: KanteStyle.smallFont
    }
    TapHandler {
        onTapped: status.sync()
    }
}
