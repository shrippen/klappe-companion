import QtQuick
import QtTest
import Companion.Bridge

// The trash page shows the session's text for when an entry was deleted, not one cut from
// the raw stamp. Runs the app's own pages against the test double of the bridge.
TestCase {
    name: "TrashTime"
    when: windowShown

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

    function test_an_entry_shows_the_deleted_text() {
        Shell.trashViewJson = JSON.stringify({
            items: [{
                project_id: "p", project: "Mythos", kind: "take", kind_text: "Take", key: "k",
                label: "12/4 T1", day: "DT05",
                deleted: "2026-12-03T21:40:00+01:00", deleted_text: "3.12. 21:40"
            }],
            copies: []
        })
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)

        win.pageStack.push(Qt.resolvedUrl("../qml/shell/TrashPage.qml"))
        tryCompare(win.pageStack, "depth", 2, 2000)

        const lines = findAll(win.pageStack.currentItem, "details", [])
        compare(lines.length, 1)
        compare(lines[0].text, "Take · Mythos · DT05 · 3.12. 21:40")
    }

    // QA Q4-15: "Wiederherstellen" said nothing.
    function test_a_restored_entry_is_named() {
        Shell.templates = { "ui.trash.restored": "%1 wiederhergestellt" }
        const comp = Qt.createComponent("../qml/shell/TrashPage.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const page = createTemporaryObject(comp, this, { width: 420, height: 800 })

        page.restore({ project_id: "p", kind: "take", key: "k", label: "12/4 T1" })

        compare(findChild(page, "restored").text, "12/4 T1 wiederhergestellt")
        Shell.templates = {}
    }
}
