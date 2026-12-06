import QtQuick
import Companion.Bridge

// A page reads its view again when the data (`source.revision`, `source.ready`) or the language
// changes. While the page is covered by another, it waits and reads once when it is visible again.
// An Item without size, as QtObject has no children. The page connects `onReread`; the page
// gives the source, so this names no module.
Item {
    id: reread

    visible: false

    // The page whose `visible` says whether it is covered.
    required property Item page
    // The object whose `revisionChanged` and `readyChanged` ask for a new reading.
    property QtObject source: null
    // False: nothing is read (no data yet, a batch of edits running).
    property bool ready: true
    // True: the page has been left, nothing is read.
    property bool gone: false
    // A change came while the page was hidden.
    property bool dirty: false

    signal reread()

    // Reads now if the page is visible, else when it is shown.
    function request() {
        if (!reread.ready || reread.gone) {
            return
        }
        if (!reread.page.visible) {
            reread.dirty = true
            return
        }
        reread.reread()
    }

    Connections {
        target: reread.source
        ignoreUnknownSignals: true
        function onRevisionChanged() {
            reread.request()
        }
        function onReadyChanged() {
            reread.request()
        }
    }
    Connections {
        target: Texts
        function onLanguageChanged() {
            reread.request()
        }
    }
    Connections {
        target: reread.page
        function onVisibleChanged() {
            if (!reread.page.visible || !reread.dirty) {
                return
            }
            reread.dirty = false
            reread.request()
        }
    }

    Component.onCompleted: reread.request()
}
