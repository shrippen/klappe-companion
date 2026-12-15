import QtQuick
import QtTest

// NF-08 regression: the camera over a day leaves the day alone. Beside it in Kirigami's column the
// day was locked and unlocked, and each time every themed item in it worked out its colours
// anew: the camera's second opening took 1.8 s on the Pixel 4. Runs the app's own Main.qml
// against the test double of the bridge (app/tests/Companion).
TestCase {
    id: tc
    name: "CameraLayer"
    width: 420
    height: 800
    when: windowShown

    property int flips: 0

    function test_camera_leaves_the_day_alone() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        verify(win, "window")
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.settled, 15000)

        win.pages.open("vfx/StartPage", { projectId: "p" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const day = win.pageStack.currentItem
        // Past the slide.
        wait(1000)
        const count = () => { tc.flips++ }
        day.enabledChanged.connect(count)

        win.pages.open("vfx/CameraPage", { owner: "o", ownerName: "n" })
        const camera = win.pages.items["vfx/CameraPage"]
        tryVerify(() => camera.visible && camera.Window.window === win, 2000, "camera shown")
        wait(1000)
        compare(win.pages.inUse["vfx/CameraPage"], true, "camera in use")

        // Back: the day is there again, and the camera waits in the pool for the next time.
        camera.leave()
        tryCompare(win.pages.inUse, "vfx/CameraPage", false, 3000)
        compare(camera.opened, false, "camera let go")
        compare(win.pageStack.currentItem, day, "day on top")
        wait(1000)

        compare(tc.flips, 0, "day locked and unlocked")
        day.enabledChanged.disconnect(count)
    }
}
