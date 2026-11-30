import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

// NF-08 regression: a page pushed on the stack is not swept by Kante's scopes. Kirigami disables
// a page while it slides in; a non-shallow scope then watched and dressed every item of the take
// view, twice (window scope and page scope): 2.2 s on the Pixel 4.
// Runs the app's own Main.qml and StartPage.qml against the test double of the bridge
// (app/tests/Companion).
TestCase {
    id: tc
    name: "PushShallow"
    width: 420
    height: 800
    when: windowShown

    // The scopes (objects with `watchedCount`) below `item` whose target is `target`.
    function scopesOf(item, target, found) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.watchedCount !== undefined && child.target === target) {
                found.push(child)
            }
            scopesOf(child, target, found)
        }
        return found
    }

    function test_push_sweeps_nothing() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        verify(win, "window")
        win.show()
        tryVerify(() => win.visible, 2000)

        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/StartPage.qml"), { projectId: "p" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        // Past the slide and past Kante's `disabledDelay`.
        wait(1000)

        compare(page.kanteScope.watchedCount, 0, "page scope watched")
        compare(Object.keys(page.kanteScope.dressed).length, 0, "page scope dressed")

        // The window's scope on its content item.
        const windowScopes = scopesOf(win.contentItem, win.contentItem, [])
        compare(windowScopes.length, 1, "window scope found")
        compare(windowScopes[0].watchedCount, 0, "window scope watched")
    }
}
