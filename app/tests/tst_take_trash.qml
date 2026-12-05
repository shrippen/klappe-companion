import QtQuick
import QtTest

// Q3-02: the page "Alle Takes" has a button to the trash, where a deleted take is found.
// Runs the app's own Main.qml against the test double of the bridge (app/tests/Companion).
TestCase {
    name: "TakeListTrash"
    when: windowShown

    // The first item below `item` with `objectName`.
    function find(item, objectName) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.objectName === objectName) {
                return child
            }
            const found = find(child, objectName)
            if (found) {
                return found
            }
        }
        return null
    }

    function test_button_opens_trash() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)

        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/TakeListPage.qml"), { start: { day: null, shownTake: "" } })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const button = find(win.pageStack.currentItem, "trashButton")
        verify(button, "trash button")

        button.clicked()
        tryCompare(win.pageStack, "depth", 3, 2000)
        compare(String(win.pageStack.currentItem).indexOf("TrashPage"), 0)
    }
}
