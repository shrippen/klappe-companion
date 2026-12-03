import QtQuick
import QtTest
import Companion.Bridge

// Audit finding 2: a text follows the language because `Texts.t` reads it, not because each page
// carries its own helper. A page that looked a text up past `Texts` (or once, at start) kept the
// old language after a switch. Runs the app's own Main.qml against the test double of the bridge
// (app/tests/Companion): its catalogue answers "en:<key>" in English and, like the call into Rust,
// is not tracked by a binding.
TestCase {
    name: "LanguageSwitch"
    width: 420
    height: 800
    when: windowShown

    function cleanup() {
        TextCatalogue.switchTo("de")
    }

    function window() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        verify(win, "window")
        win.show()
        tryVerify(() => win.visible, 2000)
        return win
    }

    function test_page_title_follows_data() {
        return [
            { tag: "StartPage", page: "StartPage.qml", props: { projectId: "p" }, key: "ui.vfx.title" },
            { tag: "HomePage", page: "HomePage.qml", props: {}, key: "ui.vfx.title" },
            { tag: "AboutPage", page: "AboutPage.qml", props: {}, key: "ui.about" }
        ]
    }

    function test_page_title_follows(data) {
        const win = window()
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/" + data.page), data.props)
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        compare(page.title, data.key)

        TextCatalogue.switchTo("en")

        compare(Texts.language, "en")
        compare(page.title, "en:" + data.key)
    }

    function test_dialog_follows() {
        const win = window()
        const comp = Qt.createComponent("../qml/vfx/ConfirmDialog.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const dialog = createTemporaryObject(comp, win.contentItem)
        compare(dialog.rejectText, "ui.cancel")
        compare(dialog.title, "ui.delete")

        TextCatalogue.switchTo("en")

        compare(dialog.rejectText, "en:ui.cancel")
        compare(dialog.title, "en:ui.delete")
    }
}
