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
            { tag: "Settings", page: "shell/SettingsPage" },
            { tag: "About", page: "shell/AboutPage" }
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

        win.showPage(data.page, {})
        tryCompare(win.pageStack, "depth", 3, 2000)

        win.pageStack.pop()
        tryCompare(win.pageStack, "depth", 2, 2000)
        compare(win.pageStack.currentItem, origin)
    }

    // Review #200: the licence texts are in the app, not only behind a link.
    function test_about_shows_the_licence_texts() {
        const comp = Qt.createComponent("../qml/Main.qml")
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        win.showPage("shell/AboutPage", {})

        findChild(win.pageStack.currentItem, "licenceTexts").clicked()
        tryVerify(() => findChild(win.pageStack.currentItem, "licence") !== null, 2000)
        verify(win.pageStack.currentItem.sources.endsWith("/vtest/app/third_party"), "the list of this version")
        findChild(win.pageStack.currentItem, "licence").clicked()

        tryVerify(() => win.pageStack.currentItem.title === "Qt", 2000)
        const list = findChild(win.pageStack.currentItem, "licenceText")
        compare(list.count, 2)
        tryVerify(() => list.itemAtIndex(0) !== null, 2000)
        const left = list.itemAtIndex(0).mapToItem(win.pageStack.currentItem, 0, 0).x
        verify(left >= 8 && left + list.itemAtIndex(0).width <= win.pageStack.currentItem.width - 8, "not at the edge")
    }
}
