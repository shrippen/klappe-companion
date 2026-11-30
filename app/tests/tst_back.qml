import QtQuick
import QtTest

// Android's Back closes the window when nothing takes the key. With the drawer open it must only
// close the drawer: one press left the app on the Pixel 4 (01.12.2026).
// Runs the app's own Main.qml against the test double of the bridge (app/tests/Companion).
TestCase {
    name: "BackWithDrawer"
    when: windowShown

    function test_back_closes_the_drawer_not_the_app() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)

        win.globalDrawer.open()
        tryVerify(() => win.globalDrawer.drawerOpen, 2000)

        // What Qt does on Android when Back reaches the window unhandled.
        win.close()

        verify(win.visible, "app closed")
        tryVerify(() => !win.globalDrawer.drawerOpen, 2000, "drawer still open")
    }
}
