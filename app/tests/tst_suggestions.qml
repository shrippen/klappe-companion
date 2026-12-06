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
            property string shownSplat: ""
            property var day: null
            property int batch: 0

            function change(work) { work() }
        }
    }

    function init() {
        Vfx.valueSet = []
        Vfx.splatViewJson = "null"
        Vfx.dayFieldsJson = "[]"
        Vfx.takeViewJson = JSON.stringify({
            id: "t1", day_id: "day-1", slate: { picture: "12", setup: "3", take: 1, label: "12/3 T1" },
            time: "2026-12-03T10:00:00+01:00", previous: null, next: null, last: null,
            setup_id: "s1", fields: [row], setup_fields: [], shot: null, splat: null,
            incomplete: false, changed_count: 0, warnings: []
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

    // The text cell of the field `id` below `item`.
    function cellOf(item, id) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.live !== undefined && child.row && child.row.id === id) {
                return child
            }
            const found = cellOf(child, id)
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
        mouseClick(chipNamed(bar, "Dunkel"))

        compare(Vfx.valueSet, ["take", "t1", "notiz", JSON.stringify("dunkel")])
        tryVerify(() => !bar.visible, 2000)
    }

    // A real tap moves the focus from the field to the chip before the tap is reported; the
    // chosen value must still be saved.
    function test_a_real_tap_takes_it() {
        const pane = makePane()
        const bar = itemWith(pane, "suggestions")
        const cell = itemWith(pane, "live")
        itemWith(cell, "cursorPosition").forceActiveFocus()
        tryVerify(() => chipNamed(bar, "Dunkel") !== null, 2000)

        mouseClick(chipNamed(bar, "Dunkel"))

        compare(Vfx.valueSet, ["take", "t1", "notiz", JSON.stringify("dunkel")])
    }

    // The answers of the take's setup offer their presets too.
    function test_the_setup_fields_show_them() {
        const json = JSON.parse(Vfx.takeViewJson)
        json.fields = []
        json.setup_fields = [Object.assign({}, row, { id: "hdri" })]
        Vfx.takeViewJson = JSON.stringify(json)
        const pane = makePane()
        const bar = itemWith(pane, "suggestions")

        const cell = cellOf(pane, "hdri")
        verify(cell, "the setup's cell")
        itemWith(cell, "cursorPosition").forceActiveFocus()
        tryVerify(() => bar.visible, 2000)
        tryVerify(() => chipNamed(bar, "Dunkel") !== null, 2000)
        mouseClick(chipNamed(bar, "Dunkel"))

        compare(Vfx.valueSet, ["setup", "s1", "hdri", JSON.stringify("dunkel")])
    }

    // The bar of a page typed into: the field is focused, the bar must show its presets and a
    // chosen one must be saved for `kind` and `id`.
    function checkBar(page, kind, id) {
        const bar = itemWith(page, "suggestions")
        verify(bar, "the bar")
        verify(!bar.visible, "none before typing")

        const cell = cellOf(page, "notiz")
        verify(cell, "the cell")
        itemWith(cell, "cursorPosition").forceActiveFocus()
        tryVerify(() => bar.visible, 2000)

        tryVerify(() => chipNamed(bar, "Dunkel") !== null, 2000)
        mouseClick(chipNamed(bar, "Dunkel"))

        compare(Vfx.valueSet, [kind, id, "notiz", JSON.stringify("dunkel")])
    }

    function test_the_splat_page_shows_and_takes_them() {
        Vfx.splatViewJson = JSON.stringify({
            id: "sp-1", label: "S1", time: null, default_date: "", room: "", light: "",
            room_suggestions: [], warnings: [], fields: [row]
        })
        const start = createTemporaryObject(starter, this, {
            shownSplat: "sp-1", day: { splats: [] }
        })
        const comp = Qt.createComponent("../qml/vfx/SplatPane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        stage.requestActivate()
        const pane = createTemporaryObject(comp, stage.contentItem, { start: start, width: 420, height: 800 })
        verify(pane, "pane")
        pane.active = true
        tryVerify(() => pane.view !== null, 2000)

        checkBar(pane, "splat", "sp-1")
    }

    function makeSplatPane(suggestions) {
        Vfx.splatViewJson = JSON.stringify({
            id: "sp-1", label: "S1", time: null, default_date: "", room: "", light: "",
            room_suggestions: suggestions, warnings: [], fields: []
        })
        const start = createTemporaryObject(starter, this, {
            shownSplat: "sp-1", day: { splats: [] }
        })
        const comp = Qt.createComponent("../qml/vfx/SplatPane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        stage.requestActivate()
        const pane = createTemporaryObject(comp, stage.contentItem, { start: start, width: 420, height: 800 })
        verify(pane, "pane")
        pane.active = true
        tryVerify(() => pane.view !== null, 2000)

        return pane
    }

    // The room of a splat offers the locations of the Klappe project; a tap sets the room.
    function test_the_room_offers_the_locations() {
        Vfx.roomSet = []
        const pane = makeSplatPane(["Sängersaal", "Burghof"])
        const bar = itemWith(pane, "suggestions")
        verify(!bar.visible, "none before typing")

        const cell = cellOf(pane, "room")
        verify(cell, "the room cell")
        itemWith(cell, "cursorPosition").forceActiveFocus()
        tryVerify(() => bar.visible, 2000)
        tryVerify(() => chipNamed(bar, "Burghof") !== null, 2000)
        mouseClick(chipNamed(bar, "Burghof"))

        compare(Vfx.roomSet, ["sp-1", "Burghof"])
    }

    function test_the_room_has_none_without_locations() {
        const pane = makeSplatPane([])
        const bar = itemWith(pane, "suggestions")

        itemWith(cellOf(pane, "room"), "cursorPosition").forceActiveFocus()
        wait(100)

        verify(!bar.visible, "nothing to offer")
    }

    function test_the_day_page_shows_and_takes_them() {
        Vfx.dayFieldsJson = JSON.stringify([row])
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        win.requestActivate()

        const day = { name: "DT01", date: "2026-12-03", splats: [], takes: [] }
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/DayPage.qml"), {
            start: { shownDay: "day-1", day: day }
        })
        tryCompare(win.pageStack, "depth", 2, 2000)

        checkBar(win.pageStack.currentItem, "day", "day-1")
    }
}
