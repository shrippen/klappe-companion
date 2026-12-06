import QtQuick
import QtQuick.Window
import QtTest
import Companion.Bridge

// LF-46: a field with presets shows them above the keyboard while it is typed in; a tap on one
// sets the value. Runs the take page against the test double of the bridge.
TestCase {
    name: "Suggestions"
    width: 420
    height: 800
    when: windowShown

    Window {
        id: stage

        width: 420
        height: 800
        visible: true
    }

    readonly property var row: ({
        id: "notiz", label: "Notiz", short: null, value: "", default_date: null,
        changed: false, gap: false, required: false, shown: null, pair: null,
        kind: { name: "text", text: "Text", unit: null, unit_first: false, group: "texts", whole_row: false,
            takes_suggestions: true, options: [], lenses: [], filters: [] },
        suggestions: [{ value: "hell", text: "Hell" }, { value: "dunkel", text: "Dunkel" }]
    })

    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property string takeId: "t1"
            property string shownTake: takeId
            property int batch: 0

            function change(work) { work() }
        }
    }

    function init() {
        Vfx.valueSet = []
        Vfx.takeViewJson = JSON.stringify({
            id: "t1", day_id: "day-1", slate: { picture: "12", setup: "3", take: 1, label: "12/3 T1" },
            time: "2026-12-03T10:00:00+01:00", previous: null, next: null, last: null,
            setup_id: "s1", fields: [row], setup_fields: [], shot: null, splat: null,
            incomplete: false, warnings: []
        })
    }

    function cleanup() {
        Vfx.takeViewJson = "null"
    }

    // The first item below `item` that has the property `name`.
    function itemWith(item, name) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child[name] !== undefined) {
                return child
            }
            const found = itemWith(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    // The first item below `item` that is named `name` for accessibility.
    function chipNamed(item, name) {
        // A list keeps its delegates in its content item.
        const kids = item.contentItem ? item.contentItem.children : item.children
        for (let i = 0; i < kids.length; i++) {
            const child = kids[i]
            if (child.accessibleName === name) {
                return child
            }
            const found = chipNamed(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    function makePane() {
        const start = createTemporaryObject(starter, this)
        const comp = Qt.createComponent("../qml/vfx/TakePane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        stage.requestActivate()
        const pane = createTemporaryObject(comp, stage.contentItem, { start: start, width: 420, height: 800 })
        verify(pane, "pane")
        pane.active = true
        tryVerify(() => pane.view !== null, 2000)

        return pane
    }

    function test_the_take_page_shows_and_takes_them() {
        const pane = makePane()
        const bar = itemWith(pane, "suggestions")
        verify(bar, "the bar")
        verify(!bar.visible, "none before typing")

        const cell = itemWith(pane, "live")
        verify(cell, "the cell")
        itemWith(cell, "cursorPosition").forceActiveFocus()
        tryVerify(() => bar.visible, 2000)

        tryVerify(() => chipNamed(bar, "Dunkel") !== null, 2000)
        const chip = chipNamed(bar, "Dunkel")
        // The chip's tap as the bar sees it (a real tap also moves the focus to the chip).
        chip.clicked()

        compare(Vfx.valueSet, ["take", "t1", "notiz", JSON.stringify("dunkel")])
        tryVerify(() => !bar.visible, 2000)
    }
}
