import QtQuick
import QtQuick.Window
import QtTest
import Companion.Bridge

// QA Q4-10: a take of a day closed and changed since says so, in one line, and only then.
TestCase {
    name: "ClosedTake"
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

    function test_a_changed_close_shows_one_line_on_the_take() {
        const closed = { state: "changed", text: "Tag abgeschlossen 21:40, danach geändert" }
        const made = pane(view("Wie Take 1", "t1"), { takes: [], close: closed })

        verify(named(made, "closedChanged").visible)
        compare(named(made, "closedChanged").text, closed.text)
    }

    function test_a_closed_day_unchanged_or_never_closed_shows_nothing_on_the_take() {
        for (const state of ["never", "closed"]) {
            const made = pane(view("Wie Take 1", "t1"), { takes: [], close: { state: state, text: "x" } })

            verify(!named(made, "closedChanged").visible, state)
        }
    }
}
