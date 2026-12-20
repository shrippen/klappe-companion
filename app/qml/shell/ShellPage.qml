import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge

// The ground of every pushed page, the shell's and every module's: Kante colours, the head with
// its back button, the way to other pages, and a re-read when the data or the language changed.
// A module's own page base inherits it.
Kirigami.ScrollablePage {
    id: page

    // The head is the page's own, as on the start pages: Kante type and a back button.
    globalToolBarStyle: Kirigami.ApplicationHeaderStyle.None
    header: Rectangle {
        implicitHeight: KanteStyle.unit(48)
        color: KanteStyle.cardColor

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: KanteStyle.unit(4)
            anchors.rightMargin: KanteStyle.unit(12)
            spacing: 0

            CutButton {
                implicitWidth: KanteStyle.unit(48)
                Layout.fillHeight: true
                color: "transparent"
                accessibleName: Texts.t("ui.back")
                onClicked: page.back()

                Text {
                    anchors.centerIn: parent
                    text: "‹"
                    color: KanteStyle.textColor
                    font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.8)
                }
            }
            Text {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: page.title
                color: KanteStyle.strongTextColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
            }
        }
    }

    // Shallow: a page sliding in is not swept (NF-08, 2.2 s -> 0.62 s on the Pixel 4).
    property Item kanteScope: KanteScope { target: page; shallow: true }
    background: Rectangle { color: KanteStyle.backgroundColor }

    // The folder under app/qml of the pages: push() names a page relative to it, or from app/qml
    // when the name has a folder ("shell/TrashPage").
    property string folder: "shell/"

    // A page reads its view again here: when Shell.revision or Texts.language changes, and at start.
    signal reload()

    // The page has been left (its entity deleted): no more reading.
    property bool gone: false

    // False while PageCache keeps the page off the stack: nothing is read until reuse() (a `warm()` reads once, for the first draw).
    property bool opened: true

    // Another page above this one: a kept one if there is (PageCache), else made from its file.
    function push(name, props) {
        const path = name.includes("/") ? name : page.folder + name
        page.Window.window.pages.open(path, props)
    }

    // A kept page is shown again: its data is read again, from the top. A subclass resets its
    // own state.
    function reuse() {
        page.opened = true
        page.gone = false
        reread.dirty = false
        page.reload()
        if (page.flickable) {
            page.flickable.contentY = -page.flickable.topMargin
        }
    }

    // PageCache took the page off the stack: it waits again.
    function released() {
        page.opened = false
    }

    // Shown over the page stack instead of in it (PageLayer).
    property bool inLayer: false

    // A screen reader reads only the page in sight: not one kept in the pool, not one below.
    readonly property bool readOut: page.opened
        && (page.inLayer || (Kirigami.ColumnView.inViewport && !page.Window.window?.pageLayer?.page))
    Accessible.ignored: !page.readOut

    // Back to the page below.
    function close() {
        if (page.inLayer) {
            page.Window.window.pageLayer.close()
            return
        }
        page.Kirigami.PageStack.pop()
    }

    // The head's button: to the page below, unless a page knows a better way.
    function back() {
        page.close()
    }

    // Another page in place of this one: back from it goes where back from here does.
    function swap(name, props) {
        const win = page.Window.window
        const pages = win.pages
        page.close()
        pages.open(name.includes("/") ? name : page.folder + name, props)
        // Kirigami's column, not laid out again yet, takes the new page for out of sight and steps to
        // the first one: the swap closed it at once (a camera on its side over a location).
        win.pageStack.currentIndex = win.pageStack.depth - 1
    }

    // Closes the page first, so that nothing reads an entity that is about to go.
    function leave() {
        page.gone = true
        page.close()
    }

    function refresh() {
        reread.request()
    }

    // Scrolls an item of the page into sight, e.g. the answer to a tap (QA Q4-09).
    function show(item) {
        settle.item = item
        settle.restart()
    }

    // An item that just became visible has its place only after the next layout.
    Timer {
        id: settle

        property Item item: null

        interval: 100
        onTriggered: keyboard.show(settle.item)
    }

    KeyboardSpace {
        id: keyboard

        target: page
        flickable: page.flickable
    }

    Reread {
        id: reread

        page: page
        source: Shell
        ready: Shell.ready && page.opened
        gone: page.gone
        onReread: page.reload()
    }
}
