import QtQuick
import QtQuick.Window
import QtTest
import Kante
import Companion.Bridge

// QA Q4-12: what the session says of where a take's values come from is shown: "Wie 12/1 T4" in
// the head of the take, and a carried number paler and marked "=" until it is typed.
TestCase {
    name: "Origin"
    width: 420
    height: 800
    when: windowShown

    Window {
        id: stage

        width: 420
        height: 800
        visible: true
    }

    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property string takeId: "t2"
            property string shownTake: takeId
            property var day: null

            function change(work) { work() }
        }
    }

    function row(carried) {
        return {
            id: "iso", label: "ISO", short: null, value: 800, default_date: null, changed: false,
            gap: false, required: false, shown: null, pair: null, suggestions: [], carried: carried,
            kind: { name: "number", text: "Zahl", unit: null, unit_first: false, options: [], lenses: [], filters: [] }
        }
    }

    function named(item, name) {
        if (item.objectName === name) {
            return item
        }
        const kids = item.contentItem && item.contentItem !== item ? [item.contentItem] : []
        for (const child of kids.concat(Array.from(item.children))) {
            const found = named(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    function view(like, previous) {
        return JSON.stringify({
            id: "t2", day_id: "day-1", slate: { picture: "14", setup: "1", take: 1, label: "14/1 T1" },
            time: "2026-12-03T10:00:00+01:00", previous: previous, next: null, last: null, like: like,
            setup_id: "s1", fields: [], setup_fields: [], shot: null, splat: null,
            incomplete: false, changed_count: 0, warnings: []
        })
    }

    function pane(json, day) {
        Vfx.takeViewJson = json
        const start = createTemporaryObject(starter, this)
        start.day = day
        const comp = Qt.createComponent("../qml/vfx/TakePane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const made = createTemporaryObject(comp, stage.contentItem, { start: start, width: 420, height: 800 })
        made.active = true
        tryVerify(() => made.view !== null, 2000)

        return made
    }

    function cleanup() {
        Vfx.takeViewJson = "null"
    }

    function test_the_head_says_what_the_take_is_like_as_the_session_worded_it() {
        const made = pane(view("Wie 12/1 T4", "t1"), { takes: [], close: { state: "never", text: "" } })

        compare(named(made, "takeLike").text, "Wie 12/1 T4")
    }

    function test_the_first_take_of_a_day_is_first() {
        const made = pane(view("", null), { takes: [], close: { state: "never", text: "" } })

        compare(named(made, "takeLike").text, "ui.take.first")
    }

    function test_a_carried_number_is_pale_and_marked() {
        const cell = createTemporaryObject(Qt.createComponent("../qml/vfx/NumberCell.qml"), stage.contentItem, { width: 200 })
        cell.row = row(true)

        compare(cell.mark, "=")
        compare(named(cell, "valueField").color, KanteStyle.mutedTextColor)
    }

    // A third of the Pixel 4's width: the word "übernommen" left "FA…" of the label.
    function test_the_mark_leaves_the_label_whole() {
        const cell = createTemporaryObject(Qt.createComponent("../qml/vfx/NumberCell.qml"), stage.contentItem, { width: 109 })
        cell.row = Object.assign(row(true), { label: "Farbtemp." })
        wait(50)

        verify(!named(cell, "cellLabel").truncated)
    }

    function test_a_typed_number_is_not_marked() {
        const cell = createTemporaryObject(Qt.createComponent("../qml/vfx/NumberCell.qml"), stage.contentItem, { width: 200 })
        cell.row = row(false)

        compare(cell.mark, "")
        compare(named(cell, "valueField").color, KanteStyle.strongTextColor)
    }

    function test_the_line_of_signs_explains_the_mark_where_it_is() {
        const day = { takes: [], close: { state: "never", text: "" } }
        const plain = pane(view("Wie 12/1 T4", "t1"), day)
        compare(named(plain, "signs").text, "ui.take.legend")

        const marked = JSON.parse(view("Wie 12/1 T4", "t1"))
        marked.fields = [Object.assign(row(true), { kind: Object.assign(row(true).kind, { group: "numbers" }) })]
        const made = pane(JSON.stringify(marked), day)

        compare(named(made, "signs").text, "ui.take.legend · ui.take.legend_carried")
    }
}
