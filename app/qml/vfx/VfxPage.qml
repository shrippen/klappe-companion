import QtQuick
import org.kde.kirigami as Kirigami
import Companion.Bridge
import "../shell"

// The ground of every pushed page of the module: the shell's page, and a re-read when the data or
// the language changed.
ShellPage {
    id: page

    // A page reads its view again here: when Shell.revision or Texts.language changes, and at start.
    signal reload()

    // The page has been left (its entity deleted): no more reading.
    property bool gone: false

    folder: "vfx/"

    // A kept page is shown again: its data is read again, from the top. A subclass resets its
    // own state.
    function reuse() {
        page.gone = false
        reread.dirty = false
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

    function refresh() {
        reread.request()
    }

    Reread {
        id: reread

        page: page
        source: Shell
        ready: Shell.ready
        gone: page.gone
        onReread: page.reload()
    }
}
