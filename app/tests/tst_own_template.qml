import QtQuick
import QtTest
import QtQuick.Controls
import Companion.Bridge

// A false colour template of the project's own (E-29): made in the settings, its bands typed.
TestCase {
    name: "OwnTemplate"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        Shell.homeProjects = [{ id: "p1", name: "Wartburg", days: [], dates: "", error: "" }]
        Light.ownTemplates = ({})
        Light.lookValue = Object.assign({}, Light.lookValue, { greenscreen: false, false_template: "arri", false_own: null })
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.settled, 45000)
    }

    function cleanup() {
        Shell.homeProjects = []
        while (win.pageStack.depth > 1) {
            win.pageStack.pop()
        }
    }

    function find(name) {
        return findChild(win.pageStack.currentItem, name)
    }

    function all(item, name, found) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.objectName === name && child.visible) {
                found.push(child)
            }
            all(child, name, found)
        }
        return found
    }

    function fields(name) {
        return all(win.pageStack.currentItem, name, [])
    }

    // The page of a template just made.
    function made() {
        win.pages.open("shell/SettingsPage", { section: "light" })
        tryVerify(() => find("templateAdd")?.visible, 3000)
        verify(!find("templateEdit").visible, "a maker's cannot be changed")
        wait(700)
        find("templateAdd").clicked()
        tryVerify(() => win.pageStack.currentItem.objectName === "ownTemplatePage", 2000)
        wait(700)
        return win.pageStack.currentItem
    }

    function type(field, text) {
        mouseClick(field)
        field.selectAll()
        for (const key of text) {
            keyClick(key)
        }
    }

    function test_bands_are_typed_and_kept() {
        const page = made()
        compare(page.title, "Vorlage 1")
        compare(fields("bandFrom").map(f => f.text), ["0", "38"])

        type(fields("bandTo")[0], "30")
        tryCompare(page, "wrong", false)
        compare(Light.ownTemplates.t0.bands[0].to, "2,5", "not before the pause")
        tryVerify(() => Light.ownTemplates.t0.bands[0].to === "30", 2000)
        verify(fields("bandTo")[0].activeFocus, "typing goes on")

        // From more than to: said, and the last right one stays.
        type(fields("bandFrom")[1], "50")
        tryCompare(page, "wrong", true, 2000)
        verify(find("templateWrong").visible)
        compare(Light.ownTemplates.t0.bands[1].from, "38")
        type(fields("bandTo")[1], "60")
        tryCompare(page, "wrong", false, 2000)
        compare([Light.ownTemplates.t0.bands[1].from, Light.ownTemplates.t0.bands[1].to], ["50", "60"])
    }

    // CodeRabbit, #202: back within half a second lost what was typed.
    function test_back_keeps_what_was_typed() {
        const page = made()
        type(fields("bandTo")[0], "30")
        compare(Light.ownTemplates.t0.bands[0].to, "2,5", "not before the pause")

        page.back()

        tryVerify(() => Light.ownTemplates.t0.bands[0].to === "30", 2000)
    }

    // A band is not added to bands that are refused: it went with the next right ones.
    function test_no_band_while_one_is_wrong() {
        const page = made()
        type(fields("bandTo")[1], "20")

        find("bandAdd").clicked()

        compare(page.wrong, true)
        compare(Light.ownTemplates.t0.bands.length, 2)
    }

    // Found on the phone, 15.12.2026: no band lay on the scale, and the × had no room beside the
    // style's padding.
    function test_the_bands_lie_on_the_scale() {
        made()
        const scale = find("templateScale")
        const green = fields("scaleBand")[1]
        verify(Math.abs(green.x - 0.38 * scale.width) < 1, "at " + green.x)
        verify(Math.abs(green.width - 0.04 * scale.width) < 1, "wide " + green.width)
        const cross = fields("bandRemove")[0]
        verify(cross.leftPadding + cross.rightPadding <= cross.width / 2, "room for the sign")
    }

    function test_bands_come_and_go() {
        const page = made()
        find("bandAdd").clicked()
        compare(fields("bandFrom").length, 3)
        compare(fields("scaleBand").length, 3)
        fields("bandRemove")[0].clicked()
        compare(fields("bandFrom").map(f => f.text), ["38", "67,5"])
        fields("bandColor")[0].activated(2)
        compare(Light.ownTemplates.t0.bands[0].color, "red")

        for (const name of ["bandRemove", "bandColor", "bandFrom", "bandAdd", "templateRemove"]) {
            const one = fields(name)[0]
            verify(one.height >= 48, name + " is " + one.height)
            const at = one.mapToItem(page, 0, 0)
            verify(at.x >= 0 && at.x + one.width <= page.width, name + " lies inside")
        }
    }

    function test_the_settings_name_it_and_it_can_go() {
        made()
        win.pageStack.pop()
        tryVerify(() => find("templateEdit")?.visible, 2000)
        compare(find("choice_t0").text, "Vorlage 1")
        find("choice_red").clicked()
        compare([Light.lookValue.false_template, Light.lookValue.false_own], ["red", null])
        tryVerify(() => !find("templateEdit").visible, 1000)
        find("choice_t0").clicked()
        compare(Light.lookValue.false_own, "t0")

        find("templateEdit").clicked()
        tryVerify(() => win.pageStack.currentItem.objectName === "ownTemplatePage", 2000)
        wait(700)
        find("templateRemove").clicked()
        const ask = findChild(win.pageStack.currentItem, "templateRemoveAsk")
        ask.accepted()
        tryVerify(() => find("templateAdd")?.visible, 2000, "back in the settings")
        compare(Object.keys(Light.ownTemplates).length, 0)
    }
}
