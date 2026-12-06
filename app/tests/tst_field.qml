import QtQuick
import QtTest
import Companion.Bridge

// Audit finding 1: the field page offers the kinds the bridge names, with their texts; it keeps
// no list of kinds and builds no key. Runs the app's own Main.qml and FieldPage against the test
// double of the bridge (app/tests/Companion).
TestCase {
    name: "FieldKinds"
    width: 420
    height: 800
    when: windowShown

    readonly property var field: ({
        id: "f", level: "take", label: "Notiz", user: true, order: 0, first: true, last: true,
        enabled: true, carry: false, required: false, condition: null, condition_choices: [],
        export_key: "notiz", suggestions: [],
        kind: { name: "text", text: "Text", unit: null, unit_first: false, group: "texts", whole_row: false, takes_suggestions: true, takes_unit: false, takes_choices: false, options: [], lenses: [], filters: [] },
        kinds: [{ value: "check", text: "Haken" }, { value: "text", text: "Text" }]
    })

    function cleanup() {
        Vfx.fieldViewJson = "null"
    }

    // The cell below `item` whose row is labelled `label`.
    function cellOf(item, label) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.row !== undefined && child.row !== null && child.row.label === label) {
                return child
            }
            const found = cellOf(child, label)
            if (found) {
                return found
            }
        }
        return null
    }

    function test_kinds_come_from_the_bridge() {
        Vfx.fieldViewJson = JSON.stringify(field)
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        verify(win, "window")
        win.show()
        tryVerify(() => win.visible, 2000)

        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/FieldPage.qml"), { fieldId: "f" })
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        tryVerify(() => page.view !== null, 2000)

        const cell = cellOf(page, "ui.field.kind")
        verify(cell, "kind picker")
        compare(cell.row.value, "text")
        compare(cell.options.length, 2)
        compare(cell.options[0].value, "check")
        compare(cell.options[0].text, "Haken")
        compare(cell.options[1].value, "text")

        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.cool.running, 5000)
        tryVerify(() => !win.pages.cool.running, 5000)
    }
}
