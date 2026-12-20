import QtQuick
import QtTest
import Companion.Bridge

// A backup taken in sends the app to the start page, which closes the settings page and its note:
// the window tells what happened.
TestCase {
    name: "ImportDone"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        tryVerify(() => win.pages.settled, 15000)
    }

    function named(item, name) {
        if (item.objectName === name) {
            return item
        }
        const kids = item.contentItem && item.contentItem !== item ? [item.contentItem] : []
        for (const child of kids.concat(Array.from(item.children))) {
            const found = named(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    function test_a_taken_in_backup_is_told_in_the_window() {
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        tryVerify(() => named(win.pageStack.currentItem, "importDialog") !== null, 5000)

        named(win.pageStack.currentItem, "importDialog").done({ off: [], offers: [] })

        const toast = findChild(win.overlay, "doneToast")
        verify(toast, "toast")
        tryVerify(() => toast.shown, 2000)
        compare(toast.text, "ui.import.done")
    }
}
