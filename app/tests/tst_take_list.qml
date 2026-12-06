import QtQuick
import QtTest

// Q1-05: a row of "Alle Takes" shows what changed against the previous take, in the words
// the session gives; a take without a change shows no line.
// Runs the app's own Main.qml against the test double of the bridge (app/tests/Companion).
TestCase {
    name: "TakeList"
    when: windowShown

    // Every item below `item` with `objectName`, in tree order.
    function findAll(item, objectName, found) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.objectName === objectName) {
                found.push(child)
            }
            findAll(child, objectName, found)
        }
        return found
    }

    function test_rows_show_the_changes_the_session_gives() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        const day = {
            takes: [
                { id: "a", slate: { label: "12/4 T1" }, time: "", incomplete: false, changes: "" },
                { id: "b", slate: { label: "12/4 T2" }, time: "", incomplete: false, changes: "Blende f/4 · Fokus von 3 m" }
            ]
        }

        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/TakeListPage.qml"), { start: { day: day, shownTake: "" } })
        tryCompare(win.pageStack, "depth", 2, 2000)

        const lines = findAll(win.pageStack.currentItem, "changes", [])
        compare(lines.length, 2)
        // The list is newest first.
        compare(lines[0].text, "Blende f/4 · Fokus von 3 m")
        verify(lines[0].visible, "the changed take shows its line")
        verify(!lines[1].visible, "a take without a change shows no line")
    }
}
