import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import "../shell/data.js" as Data
import "../shell"

// LF-02: the current day. Head with the day (a tap opens its fields), the four tabs below
// (Takes, Splats, Offen, Export). The tabs are made once and swap their data, so a tap on a tab
// or on "Nächster Take" shows the new view at once (NF-08); no page is pushed per take.
Kirigami.Page {
    id: start

    // The project the day belongs to (the current one); set by the page that opens the day.
    property string projectId: ""
    // What the person chose; an id that is no longer there falls back to the newest.
    property string dayId: ""
    property string takeId: ""
    property string splatId: ""
    property int tab: 0
    // What the start page's thumb bar asked for (media.js: a photo, a voice note): begun once
    // for the newest take when the day is entered.
    property string wish: ""
    // The tabs lie where the thumb bar of the start page was: a second tap that follows the one
    // that opened the page is not for them.
    Timer {
        id: strayTaps

        interval: 500
    }
    // The first view of a day was read: a day without a take then opens the sheet (LF-02).
    property bool entered: false
    // False while PageCache keeps the page: it is warmed (read, cells built) but enters nothing until reuse().
    property bool opened: true

    property var days: []
    // The shown day's view, null with no day.
    property var day: null
    readonly property string shownDay: day ? day.id : ""
    readonly property string shownTake: pick(takeId, day ? day.takes : [])
    readonly property string shownSplat: pick(splatId, day ? day.splats : [])
    readonly property var panes: [takePane, splatPane, openPane, exportPane]

    // Calls inside `change` read the views once, when the last one is done.
    property int batch: 0
    property bool refreshing: false
    // The keyboard is up: what is not needed for typing makes room for the field (QA Q4-09).
    property bool typing: Qt.inputMethod.visible

    // The chosen entity if the list still has it, else the last one (the newest).
    function pick(chosen, list) {
        if (list.some(e => e.id === chosen)) {
            return chosen
        }
        return list.length > 0 ? list[list.length - 1].id : ""
    }

    // The text the page shows for the entity with this id, e.g. "5/2 T3" of a take.
    function labelOf(list, id, text) {
        const found = list.find(e => e.id === id)
        return found ? text(found) : ""
    }

    // Runs `work` (commands that may change which entity is shown) and reads the views after.
    function change(work) {
        start.batch++
        try {
            work()
        } finally {
            start.batch--
        }
        start.refresh()
    }

    function refresh() {
        reread.request()
    }

    function read() {
        start.refreshing = true
        const list = Data.parse(Vfx.dayList()) ?? []
        const id = start.pick(start.dayId, list)
        start.days = list
        start.dayId = id
        start.day = id !== "" ? Data.parse(Vfx.dayView(id)) : null
        for (const pane of start.panes) {
            pane.stale = true
        }
        start.refreshing = false
        start.panes[start.tab].refreshIfStale()
    }

    function load() {
        start.read()
        start.enter()
    }

    // PageCache draws the kept page once with the newest day of the current project, so its
    // cells are built before the first tap (NF-08). It enters nothing, opens no sheet, takes no
    // focus: `opened` stays false. Nothing to read without an open project.
    function warm() {
        start.read()
    }

    // A kept page (PageCache) is shown for the day in `dayId`: nothing of the day before stays,
    // neither its take, splat, tab, sheet nor fill offer.
    function reuse() {
        start.opened = true
        start.takeId = ""
        start.splatId = ""
        start.tab = 0
        start.entered = false
        takePane.sheetOpen = false
        takePane.hideToasts()
        takePane.toTop()
        strayTaps.restart()
        reread.dirty = false
        start.load()
    }

    // PageCache took the page off the stack: it waits again, inert.
    function released() {
        start.opened = false
    }

    // Opened from "Weiter" or the project page: a day without a take starts with the sheet of
    // its first, as the Takes tab and a new day do (LF-02).
    function enter() {
        if (start.entered || !start.day) {
            return
        }
        start.entered = true
        if (start.tab === 0 && start.day.take_count === 0) {
            start.wish = ""
            takePane.sheetOpen = true
        }
    }

    // Only once the page is on the stack: a page pushed above it before that is lost. Later: the
    // take shown is then the one just read.
    readonly property bool wishDue: wish !== "" && entered && Kirigami.PageStack.pageStack !== null
    onWishDueChanged: {
        if (start.wishDue) {
            Qt.callLater(start.fulfil)
        }
    }

    function fulfil() {
        const wish = start.wish
        start.wish = ""
        if (wish !== "") {
            takePane.capture(wish)
        }
    }

    // Another take or splat was picked (a chip, a jump): what was typed is saved for the old one
    // (leaving the field ends the edit), then the view is read again at once.
    function reselect() {
        if (!start.opened || start.refreshing || start.batch > 0) {
            return
        }
        const typing = start.Window.window.activeFocusItem
        if (typing) {
            typing.focus = false
        }
        for (const pane of start.panes) {
            pane.stale = true
        }
        start.panes[start.tab].refreshIfStale()
    }
    onShownTakeChanged: Qt.callLater(start.reselect)
    onShownSplatChanged: Qt.callLater(start.reselect)

    // A tab opened: the take tab of a day without a take opens the sheet of its first (LF-02).
    function openTab(index) {
        start.Window.window.timing?.begin("tab:" + index)
        start.tab = index
        if (index === 0 && start.day && start.day.take_count === 0) {
            takePane.sheetOpen = true
        }
        start.panes[index].refreshIfStale()
    }

    function jump(kind, id) {
        if (kind === "take") {
            start.takeId = id
            start.openTab(0)
        } else if (kind === "splat") {
            start.splatId = id
            start.openTab(1)
        } else {
            start.openDay()
        }
    }

    function openDay() {
        start.Window.window.pages.open("vfx/DayPage", { start: start })
    }

    title: day ? day.name : Texts.t("ui.vfx.title")
    padding: 0
    globalToolBarStyle: Kirigami.ApplicationHeaderStyle.None
    background: Rectangle { color: KanteStyle.backgroundColor }
    // Shallow: a page sliding in is not swept (NF-08, 2.2 s -> 0.62 s on the Pixel 4).
    property Item kanteScope: KanteScope { target: start; shallow: true }

    Reread {
        id: reread

        page: start
        source: Shell
        // Calls inside `change` read once, when the last one is done.
        ready: Shell.ready && start.batch === 0 && start.opened
        onReread: start.load()
    }

    AddDialog {
        id: dayDialog

        label: Texts.t("ui.day.name")
        propose: () => Vfx.dayProposal()
        add: name => Vfx.addDay(name)
        onDone: id => {
            Shell.openDay(start.projectId, id)
            start.change(() => {
                start.dayId = id
                start.takeId = ""
                start.splatId = ""
                start.tab = 0
            })
            start.openTab(0)
        }
    }
    ConfirmDialog {
        id: removeTake

        question: Data.fill(Texts.t("ui.take.delete_ask"), [start.labelOf(start.day ? start.day.takes : [], start.shownTake, t => t.slate.label)])
        onAccepted: start.change(() => {
            Vfx.remove("take", start.shownTake)
            start.takeId = ""
        })
    }
    ConfirmDialog {
        id: removeSplat

        question: Data.fill(Texts.t("ui.splat.delete_ask"), [start.labelOf(start.day ? start.day.splats : [], start.shownSplat, s => s.label)])
        onAccepted: start.change(() => {
            Vfx.remove("splat", start.shownSplat)
            start.splatId = ""
        })
    }

    // The day's "more" menu in Kante's look (the platform drew it white on Android).
    // Made when first opened, not with the page (NF-08).
    Loader {
        id: more

        active: false

        sourceComponent: QQC2.Menu {
            id: menu

            objectName: "moreMenu"
            KantePopupSkin { popup: menu }

            KanteMenuItem {
                text: Texts.t("ui.take.all")
                visible: start.tab === 0 && start.shownTake !== ""
                onTriggered: start.Window.window.pages.open("vfx/TakeListPage", { start: start })
            }
            KanteMenuItem {
                text: Texts.t("ui.take.delete")
                visible: start.tab === 0 && start.shownTake !== ""
                destructive: true
                onTriggered: removeTake.open()
            }
            KanteMenuItem {
                text: Texts.t("ui.splat.delete")
                visible: start.tab === 1 && start.shownSplat !== ""
                destructive: true
                onTriggered: removeSplat.open()
            }
            KanteMenuItem {
                text: Texts.t("ui.day.fields")
                onTriggered: start.openDay()
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // The head: the menu, the day (a tap opens its fields), more.
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: KanteStyle.unit(48)
            color: KanteStyle.cardColor

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: KanteStyle.unit(4)
                anchors.rightMargin: KanteStyle.unit(4)
                spacing: 0

                CutButton {
                    implicitWidth: KanteStyle.unit(48)
                    Layout.fillHeight: true
                    color: "transparent"
                    accessibleName: Texts.t("ui.back")
                    onClicked: start.Kirigami.PageStack.pop()

                    Text {
                        anchors.centerIn: parent
                        text: "‹"
                        color: KanteStyle.textColor
                        font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.8)
                    }
                }
                CutButton {
                    implicitWidth: KanteStyle.unit(48)
                    Layout.fillHeight: true
                    color: "transparent"
                    accessibleName: Texts.t("ui.menu")
                    onClicked: start.Window.window.globalDrawer.open()

                    Column {
                        anchors.centerIn: parent
                        spacing: KanteStyle.unit(4)

                        Repeater {
                            model: 3

                            Rectangle { width: KanteStyle.unit(20); height: KanteStyle.unit(3); color: KanteStyle.textColor }
                        }
                    }
                }
                CutButton {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.margins: KanteStyle.unit(4)
                    color: "transparent"
                    accessibleName: Texts.t("ui.day.fields")
                    edge: start.day && start.day.incomplete ? KanteStyle.warningColor : "transparent"
                    onClicked: start.openDay()

                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        x: KanteStyle.unit(10)
                        width: parent.width - KanteStyle.unit(20)
                        elide: Text.ElideRight
                        text: start.day ? start.day.name + " · " + start.day.date : Texts.t("ui.day.none")
                        color: KanteStyle.strongTextColor
                        font: KanteStyle.labelFont()
                    }
                }
                CutButton {
                    id: moreButton

                    objectName: "moreButton"
                    visible: start.day !== null
                    implicitWidth: KanteStyle.unit(48)
                    Layout.fillHeight: true
                    color: "transparent"
                    accessibleName: Texts.t("ui.more")
                    onClicked: {
                        more.active = true
                        more.item.popup(moreButton, moreButton.width - more.item.width, moreButton.height)
                    }

                    Row {
                        anchors.centerIn: parent
                        spacing: KanteStyle.unit(4)

                        Repeater {
                            model: 3

                            Rectangle { width: KanteStyle.unit(4); height: KanteStyle.unit(4); color: KanteStyle.textColor }
                        }
                    }
                }
            }
        }

        SyncStatus {
            Layout.fillWidth: true
            page: start
        }

        KanteEmptyState {
            visible: start.day === null
            Layout.fillWidth: true
            Layout.fillHeight: true
            title: Texts.t("ui.start.empty")
            text: Texts.t("ui.start.empty_hint")

            KanteButton {
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                text: Texts.t("ui.day.add")
                onClicked: dayDialog.ask()
            }
        }

        StackLayout {
            visible: start.day !== null
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: start.tab

            TakePane { id: takePane; start: start; active: start.tab === 0 }
            SplatPane { id: splatPane; start: start; active: start.tab === 1 }
            OpenPane { id: openPane; start: start; active: start.tab === 2 }
            ExportPane { id: exportPane; start: start; active: start.tab === 3 }
        }

        // The tabs (LF-02): the last take and splat and the number of open points ride on them.
        Rectangle {
            objectName: "tabBar"
            visible: start.day !== null && !start.typing
            Layout.fillWidth: true
            implicitHeight: KanteStyle.unit(60)
            color: KanteStyle.cardColor

            Row {
                anchors.fill: parent

                Repeater {
                    model: ["ui.tab.takes", "ui.tab.splats", "ui.tab.open", "ui.tab.export"]

                    Item {
                        id: tabItem

                        required property string modelData
                        required property int index
                        readonly property bool current: start.tab === index

                        width: parent.width / 4
                        height: parent.height
                        Accessible.role: Accessible.PageTab
                        Accessible.name: Texts.t(modelData)

                        Rectangle {
                            width: parent.width
                            height: KanteStyle.edgeWidth
                            color: tabItem.current ? KanteStyle.focusColor : "transparent"
                        }
                        Column {
                            anchors.centerIn: parent
                            spacing: KanteStyle.unit(2)

                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: Texts.t(tabItem.modelData)
                                color: tabItem.current ? KanteStyle.focusColor : KanteStyle.mutedTextColor
                                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
                            }
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: start.noteOf(tabItem.index)
                                color: tabItem.index === 2 ? KanteStyle.warningColor : KanteStyle.mutedTextColor
                                font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
                            }
                        }
                        TapHandler {
                            onTapped: {
                                if (!strayTaps.running) {
                                    start.openTab(tabItem.index)
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // What rides on a tab: "12/4 T3" of the last take, "S3" of the last splat, the open count.
    function noteOf(index) {
        if (!start.day) {
            return " "
        }
        const takes = start.day.takes
        const splats = start.day.splats
        if (index === 0 && takes.length > 0) {
            return takes[takes.length - 1].slate.label
        }
        if (index === 1 && splats.length > 0) {
            return splats[splats.length - 1].label
        }
        if (index === 2 && start.day.open_count > 0) {
            return String(start.day.open_count)
        }
        return " "
    }
}
