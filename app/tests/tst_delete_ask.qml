import QtQuick
import QtTest
import Companion.Bridge
import Kante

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
        Vfx.takeViewJson = JSON.stringify({ id: "t2", slate: day.takes[1].slate, time: null, time_text: "09:41", previous: null, next: null, last: null,
            like: "", changed_count: 0, warnings: [], fields: [], setup_fields: [], media: [], setup_id: "" })
        Vfx.splatViewJson = JSON.stringify({ id: "sp-1", label: "S1", time: null, default_date: "2026-12-03", room: "", room_suggestions: [], light: "",
            warnings: [], fields: [], media: [] })
        Shell.templates = {
            "ui.take.delete_ask": "Take %1 löschen? Er kommt in den Papierkorb.",
            "ui.project.delete_ask": "„%1“ löschen? Es kommt in den Papierkorb."
        }
        Shell.homeProjects = [{ id: "p1", name: "Sturmnacht", days: [] }]
    }

    function cleanup() {
        Vfx.dayListJson = "[]"
        Vfx.dayViewJson = "null"
        Vfx.takeViewJson = "null"
        Vfx.splatViewJson = "null"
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

    // Owner, 15.12.2026: the delete sits on the take's and the splat's page, not in the menu. A tap
    // says how, a hold asks, and only the answer deletes.
    function test_the_delete_is_held_then_asked_data() {
        return [{ tag: "take", tab: 0, button: "takeDelete", gone: "take:t2" },
                { tag: "splat", tab: 1, button: "splatDelete", gone: "splat:sp-1" }]
    }
    function test_the_delete_is_held_then_asked(data) {
        const win = openPage("../qml/vfx/StartPage.qml", { dayId: "day-1", projectId: "p1" })
        const page = win.pageStack.currentItem
        tryVerify(() => page.day !== null, 2000)
        page.openTab(data.tab)
        const button = findChild(page, data.button)
        tryVerify(() => button?.visible === true, 2000)
        Vfx.removals = []
        const asks = ((found) => { holders(page, found); return found })([])
        const dialog = () => asks.map(a => a.data[0].item).find(d => d?.visible) ?? null
        let view = button.parent
        while (view.contentY === undefined) {
            view = view.parent
        }
        view.contentY = Math.max(0, view.contentHeight - view.height)
        // The pages made in the background take the focus while they are.
        tryVerify(() => win.pages.settled, 45000)
        // The page has slid in, else the click meets the one below.
        tryVerify(() => button.mapToItem(null, 0, 0).x < KanteStyle.unit(20), 3000)
        verify(button.height >= KanteStyle.unit(48), "high enough for a finger")

        mouseClick(button)
        tryVerify(() => button.telling, 2000, "a tap says how")
        wait(300)
        compare(dialog(), null, "and asks nothing")

        // Enter and the space key cannot hold: they ask at once. A key presses the button first, as a
        // finger does (review of #190).
        for (const key of [Qt.Key_Return, Qt.Key_Space]) {
            button.forceActiveFocus(Qt.TabFocusReason)
            keyClick(key)
            tryVerify(() => dialog() !== null, 2000, "asked by key " + key)
            dialog().reject()
            tryVerify(() => dialog() === null, 2000)
        }

        // Android gives a control the focus as the finger leaves: taken from the dialog just opened,
        // the system's back closed the app instead (Pixel 4, 15.12.2026).
        verify(!(button.focusPolicy & ~Qt.TabFocus), "no focus by a finger: " + button.focusPolicy)
        mousePress(button)
        tryVerify(() => dialog() !== null, 3000, "held, it asks")
        mouseRelease(button)
        dialog().reject()
        tryVerify(() => dialog() === null, 2000)
        compare(Vfx.removals.length, 0)

        // A screen reader cannot hold either.
        button.click()
        tryVerify(() => dialog() !== null, 2000, "asked by a screen reader")
        dialog().accept()
        compare(Vfx.removals.join(), data.gone)
    }
    // The delete dialogs' holders anywhere below `item`.
    function holders(item, found) {
        for (const child of Array.from(item.data ?? [])) {
            if (child.question !== undefined) {
                found.push(child)
                continue
            }
            holders(child, found)
        }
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
