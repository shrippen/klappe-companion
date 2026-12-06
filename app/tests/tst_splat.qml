import QtQuick
import QtTest
import Companion.Bridge

// LF-17: the take screen shows the scan of the take and sets the one chosen, also "no scan".
TestCase {
    name: "SplatChoice"
    width: 420
    height: 800
    when: windowShown

    readonly property var row: ({
        id: "splat", label: "Scan", short: null, value: "sp-1", default_date: null,
        changed: false, gap: false, required: false, shown: null, pair: null, suggestions: [],
        kind: { name: "choice", text: "Choice", unit: null, unit_first: false, group: "choices", whole_row: true, lenses: [], filters: [],
            options: [{ value: "", text: "kein Scan" }, { value: "sp-1", text: "S1" }, { value: "sp-2", text: "S2" }] }
    })

    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property string takeId: ""
            property string shownTake: "t1"
            property int batch: 0

            function change(work) { work() }
        }
    }

    function init() {
        Vfx.splatSet = "unset"
        Vfx.splatSetFor = ""
        Vfx.takeViewJson = JSON.stringify({
            id: "t1", day_id: "day-1", slate: { picture: "12", setup: "3", take: 1, label: "12/3 T1" },
            time: "2026-12-03T10:00:00+01:00", previous: null, setup_id: "s1", fields: [],
            setup_fields: [], shot: null, splat: row, incomplete: false, changed_count: 0, warnings: []
        })
    }

    function cleanup() {
        Vfx.takeViewJson = "null"
    }

    function makePane() {
        const start = createTemporaryObject(starter, this)
        const comp = Qt.createComponent("../qml/vfx/TakePane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const pane = createTemporaryObject(comp, this, { start: start, width: 420, height: 800 })
        verify(pane, "pane")
        pane.active = true
        tryVerify(() => pane.view !== null, 2000)

        return pane
    }

    // All items below `item` that have the property `name`.
    function itemsWith(item, name, found) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child[name] !== undefined) {
                found.push(child)
            }
            itemsWith(child, name, found)
        }
        return found
    }

    function chip(pane, text) {
        const chips = itemsWith(pane, "accessibleName", [])
        return chips.find(c => c.accessibleName === text)
    }

    function test_a_chosen_scan_goes_to_its_take() {
        const pane = makePane()

        const target = chip(pane, "S2")
        verify(target, "chip S2")
        target.clicked()

        compare(Vfx.splatSetFor, "t1")
        compare(Vfx.splatSet, "sp-2")
    }

    function test_no_scan_sends_an_empty_id() {
        const pane = makePane()

        const target = chip(pane, "kein Scan")
        verify(target, "chip kein Scan")
        target.clicked()

        compare(Vfx.splatSetFor, "t1")
        compare(Vfx.splatSet, "")
    }

    // LF-78: the line of who changed the take last is the session's text; not there for none.
    function test_the_line_of_who_changed_the_take_is_shown() {
        const view = JSON.parse(Vfx.takeViewJson)
        view.changed_by = "Zuletzt: VFX-Assistenz · 11:42"
        Vfx.takeViewJson = JSON.stringify(view)
        const pane = makePane()

        const line = itemsWith(pane, "objectName", []).find(i => i.objectName === "whoLine")
        verify(line, "the line")
        compare(line.line, "Zuletzt: VFX-Assistenz · 11:42")
        compare(line.text, "Zuletzt: VFX-Assistenz · 11:42")
    }

    function test_a_take_never_edited_has_no_line() {
        const pane = makePane()

        const line = itemsWith(pane, "objectName", []).find(i => i.objectName === "whoLine")
        verify(line, "the line")
        compare(line.line, "")
        compare(line.visible, false)
    }

    // QA Q2-05: the count the session gives, a new scan included, is shown.
    function test_the_count_of_the_session_is_shown() {
        const view = JSON.parse(Vfx.takeViewJson)
        view.changed_count = 1
        Vfx.takeViewJson = JSON.stringify(view)
        const pane = makePane()

        compare(pane.changedCount, 1)
    }
}
