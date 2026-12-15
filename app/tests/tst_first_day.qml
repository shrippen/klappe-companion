import QtQuick
import QtTest
import Companion.Bridge

// The name of the first shooting day on the settings page: a preset or one's own is saved; one
// the session refuses is told.
TestCase {
    name: "FirstDay"
    when: windowShown

    function init() {
        Shell.homeProjects = [{ id: "p1", name: "Nachtwache", days: [], takes: 0 }]
        Vfx.firstDaySet = []
        Vfx.firstDayTaken = true
        Vfx.settingsViewJson = JSON.stringify({
            scan_gap_h: 2, day_start: "07:00", day_end: "19:00", focus_unit: "m",
            first_day: "DT01", day_presets: ["DT01", "Tag 01", "Day 01"]
        })
    }

    function cleanup() {
        Vfx.settingsViewJson = "null"
        Shell.homeProjects = []
    }

    // The first item below `item` whose `prop` is `value`.
    function find(item, prop, value) {
        const kids = item.contentItem && item.contentItem !== item ? item.contentItem.children : item.children
        for (let i = 0; i < kids.length; i++) {
            const child = kids[i]
            if (child[prop] === value) {
                return child
            }
            const found = find(child, prop, value)
            if (found) {
                return found
            }
        }
        return null
    }

    function settings() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        win.showPage("shell/SettingsPage", { section: "vfx" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        // The module's section, loaded by the project's settings page.
        tryVerify(() => find(page, "dayNote", "") !== null, 2000)
        const section = find(page, "dayNote", "")
        tryVerify(() => section.view.first_day === "DT01", 2000)

        return section
    }

    function test_a_preset_is_saved() {
        const page = settings()
        const button = find(page, "text", "Tag 01")
        verify(button, "the preset")

        button.clicked()

        compare(Vfx.firstDaySet, ["Tag 01"])
        compare(page.dayNote, "")
    }

    function test_the_chosen_preset_is_marked() {
        const page = settings()

        verify(find(page, "text", "✓ DT01"), "the chosen one")
    }

    function test_a_refused_name_is_told() {
        Vfx.firstDayTaken = false
        const page = settings()

        page.saveFirstDay("Tag")

        compare(Vfx.firstDaySet, ["Tag"])
        compare(page.dayNote, Texts.t("ui.project.first_day_bad"))
    }
}
