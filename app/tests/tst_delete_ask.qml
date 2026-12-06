import QtQuick
import QtTest
import Companion.Bridge

// QA Q2-04: a delete question names the item as the page shows it, so the wrong one is not
// deleted. Runs the app's own pages against the test double of the bridge.
TestCase {
    name: "DeleteAsk"
    width: 420
    height: 800
    when: windowShown

    readonly property var day: ({
        id: "day-1", name: "DT05", date: "2026-12-03", take_count: 2, incomplete: false,
        open_count: 0, close: { state: "never", text: "" },
        takes: [
            { id: "t1", slate: { picture: "5", setup: "2", take: 2, label: "5/2 T2" } },
            { id: "t2", slate: { picture: "5", setup: "2", take: 3, label: "5/2 T3" } }
        ],
        splats: [{ id: "sp-1", label: "S1" }]
    })

    function init() {
        Vfx.dayListJson = JSON.stringify([{ id: "day-1", name: "DT05", date: "2026-12-03", close: { state: "never", text: "" } }])
        Vfx.dayViewJson = JSON.stringify(day)
        Shell.templates = {
            "ui.take.delete_ask": "Take %1 löschen? Er kommt in den Papierkorb.",
            "ui.project.delete_ask": "„%1“ löschen? Es kommt in den Papierkorb."
        }
        Shell.homeProjects = [{ id: "p1", name: "Sturmnacht", days: [] }]
    }

    function cleanup() {
        Vfx.dayListJson = "[]"
        Vfx.dayViewJson = "null"
        Shell.templates = ({})
        Shell.homeProjects = []
    }

    // The first object below `item` that has the property `name`; dialogs sit in the data.
    function withProperty(item, name) {
        for (let i = 0; i < item.data.length; i++) {
            const child = item.data[i]
            if (child[name] !== undefined) {
                return child
            }
            const found = child.data ? withProperty(child, name) : null
            if (found) {
                return found
            }
        }
        return null
    }

    function openPage(url, properties) {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        verify(win, "window")
        win.show()
        tryVerify(() => win.visible, 2000)

        win.pageStack.push(Qt.resolvedUrl(url), properties)
        tryCompare(win.pageStack, "depth", 2, 2000)

        return win
    }

    // PageCache has finished its async preload; torn down earlier it calls into a dead window.
    function settle(win) {
        tryVerify(() => win.pages.cool.running, 5000)
        tryVerify(() => !win.pages.cool.running, 5000)
    }

    function test_the_take_question_names_the_slate() {
        const win = openPage("../qml/vfx/StartPage.qml", { dayId: "day-1", projectId: "p1" })
        const page = win.pageStack.currentItem
        tryVerify(() => page.day !== null, 2000)

        const ask = withProperty(page, "question")
        verify(ask, "the delete dialog")
        verify(ask.question.indexOf("5/2 T3") >= 0, ask.question)
        verify(ask.question.indexOf("Papierkorb") >= 0, ask.question)
        settle(win)
    }

    function test_the_project_question_names_the_project() {
        const win = openPage("../qml/vfx/ProjectPage.qml", { projectId: "p1" })
        const page = win.pageStack.currentItem
        tryVerify(() => page.project !== null, 2000)

        const ask = withProperty(page, "question")
        verify(ask, "the delete dialog")
        verify(ask.question.indexOf("Sturmnacht") >= 0, ask.question)
        verify(ask.question.indexOf("Papierkorb") >= 0, ask.question)
        settle(win)
    }
}
