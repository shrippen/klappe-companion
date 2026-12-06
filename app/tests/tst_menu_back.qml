import QtQuick
import QtTest

// Q2-03: a page of the side menu (settings, about) goes on top of the page the person came from,
// so "back" returns there instead of to the project list.
// Runs the app's own Main.qml against the test double of the bridge (app/tests/Companion).
TestCase {
    name: "MenuBack"
    when: windowShown

    function test_menu_page_returns_to_origin_data() {
        return [
            { tag: "Settings", page: "shell/SettingsPage", withApp: true },
            { tag: "About", page: "shell/AboutPage", withApp: false }
        ]
    }

    function test_menu_page_returns_to_origin(data) {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)

        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/StartPage.qml"), { projectId: "p" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const origin = win.pageStack.currentItem

        win.showPage(data.page, data.withApp ? { app: win } : {})
        tryCompare(win.pageStack, "depth", 3, 2000)

        win.pageStack.pop()
        tryCompare(win.pageStack, "depth", 2, 2000)
        compare(win.pageStack.currentItem, origin)
    }
}
