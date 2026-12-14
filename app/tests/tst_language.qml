import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform

// Audit finding 2: a text follows the language because `Texts.t` reads it, not because each page
// carries its own helper. A page that looked a text up past `Texts` (or once, at start) kept the
// old language after a switch. Audit finding 3: the session decides the language, the shell only
// hands it the device's; a number follows through `Texts.number`. Runs the app's own Main.qml
// against the test double of the bridge (app/tests/Companion): its catalogue answers "en:<key>"
// in English and, like the call into Rust, is not tracked by a binding.
TestCase {
    name: "LanguageSwitch"
    width: 420
    height: 800
    when: windowShown

    function cleanup() {
        Shell.switchTo("de")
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
            { tag: "StartPage", page: "vfx/StartPage.qml", props: { projectId: "p" }, key: "ui.vfx.title" },
            { tag: "ProjectChoicePage", page: "shell/ProjectChoicePage.qml", props: {}, key: "ui.project.choose" },
            { tag: "AboutPage", page: "shell/AboutPage.qml", props: {}, key: "ui.about" }
        ]
    }

    function test_page_title_follows(data) {
        const win = window()
        win.pageStack.push(Qt.resolvedUrl("../qml/" + data.page), data.props)
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        compare(page.title, data.key)

        Shell.switchTo("en")

        compare(Texts.language, "en")
        compare(page.title, "en:" + data.key)
    }

    function test_dialog_follows() {
        const win = window()
        const comp = Qt.createComponent("../qml/shell/ConfirmDialog.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const holder = createTemporaryObject(comp, win.contentItem)
        // The dialog is made at the first open, inside a Loader of the data.
        holder.open()
        const dialog = holder.data[0].item
        compare(dialog.rejectText, "ui.cancel")
        compare(dialog.title, "ui.delete")

        Shell.switchTo("en")

        compare(dialog.rejectText, "en:ui.cancel")
        compare(dialog.title, "en:ui.delete")
    }

    function test_device_language_goes_to_the_session() {
        window()

        compare(Shell.deviceLang, Platform.language)
    }

    // The text field of a NumberCell: the item with an echo mode.
    function field(item) {
        if (item.echoMode !== undefined) {
            return item
        }
        for (let i = 0; i < item.children.length; ++i) {
            const found = field(item.children[i])
            if (found) {
                return found
            }
        }
        return null
    }

    function test_number_follows() {
        const win = window()
        const comp = Qt.createComponent("../qml/vfx/NumberCell.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const cell = createTemporaryObject(comp, win.contentItem, { row: { value: 2.8 } })
        const input = field(cell)
        verify(input, "text field")
        compare(input.text, "2,8")

        Shell.switchTo("en")

        compare(input.text, "2.8")
    }
}
