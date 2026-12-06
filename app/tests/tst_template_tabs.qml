import QtQuick
import QtTest
import Companion.Bridge

// Audit finding 4: the template's tabs come from the session; they follow it also while the
// lens list is the open tab (the page is kept warm and read again, e.g. after a language change).
TestCase {
    name: "TemplateTabs"
    width: 420
    height: 800
    when: windowShown

    function view(take) {
        return JSON.stringify({ level: "take", title: take, fields: [],
            levels: [{ value: "take", text: take }] })
    }

    function cleanup() {
        Vfx.templateViewJson = "null"
    }

    function test_tabs_follow_the_session_on_the_lens_tab() {
        Vfx.templateViewJson = view("Take")
        const comp = Qt.createComponent("../qml/vfx/TemplatePage.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const page = createTemporaryObject(comp, this)
        page.reload()
        compare(page.tabs[0].text, "Take")

        page.level = "lenses"
        Vfx.templateViewJson = view("Take EN")
        page.reload()

        compare(page.tabs[0].text, "Take EN")
    }
}
