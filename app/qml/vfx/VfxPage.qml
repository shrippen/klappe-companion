import QtQuick
import org.kde.kirigami as Kirigami
import Companion.Bridge
import "../shell"

// The ground of every pushed page of the module: the shell's page, and a re-read when the data or
// the language changed.
ShellPage {
    id: page

    // A page reads its view again here: when Vfx.revision or Texts.language changes, and at start.
    signal reload()

    // The page has been left (its entity deleted): no more reading.
    property bool gone: false

    folder: "vfx/"

    // A kept page is shown again: its data is read again, from the top. A subclass resets its
    // own state.
    function reuse() {
        page.gone = false
        page.dirty = false
        page.reload()
        if (page.flickable) {
            page.flickable.contentY = -page.flickable.topMargin
        }
    }

    // Closes the page first, so that nothing reads an entity that is about to go.
    function leave() {
        page.gone = true
        page.Kirigami.PageStack.pop()
    }

    // A change came while the page was hidden: it is read again when shown.
    property bool dirty: false
    onVisibleChanged: {
        if (page.visible && page.dirty) {
            page.dirty = false
            page.refresh()
        }
    }

    function refresh() {
        if (!Vfx.ready || page.gone) {
            return
        }
        if (!page.visible) {
            page.dirty = true
            return
        }
        page.reload()
    }

    Connections {
        target: Vfx
        function onRevisionChanged() {
            page.refresh()
        }
        function onReadyChanged() {
            page.refresh()
        }
    }
    Connections {
        target: Texts
        function onLanguageChanged() {
            page.refresh()
        }
    }
    Component.onCompleted: page.refresh()
}
