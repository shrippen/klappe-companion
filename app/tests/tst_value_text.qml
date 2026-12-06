import QtQuick
import QtTest
import Companion.Bridge

// Audit finding 7: the take page shows a filter and a time as the session writes them
// (`value[].text`, `shown`); the cells build no text of their own. Runs the app's own cells.
TestCase {
    name: "ValueText"
    width: 420
    height: 300
    when: windowShown

    function row(kind, value, shown) {
        return {
            id: "f", label: "Feld", short: null, value: value, default_date: "2026-12-03",
            changed: false, gap: false, required: false, shown: shown, pair: null, suggestions: [],
            kind: { name: kind, text: kind, unit: null, unit_first: false, options: [], lenses: [], filters: [] }
        }
    }

    // The visible texts below `item`, in order.
    function texts(item) {
        let found = []
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.visible && child.text !== undefined && typeof child.text === "string") {
                found.push(child.text)
            }
            found = found.concat(texts(child))
        }
        return found
    }

    function make(file, data) {
        const comp = Qt.createComponent("../qml/vfx/" + file)
        compare(comp.status, Component.Ready, comp.errorString())
        const cell = createTemporaryObject(comp, stage.contentItem, { width: 400 })
        verify(cell)
        // Set after creation: initial properties turn a list into a non-array.
        cell.row = data
        return cell
    }

    Window {
        id: stage

        width: 420
        height: 300
        visible: true
    }

    function test_filter_chips_show_the_text_of_the_session() {
        const value = [
            { filter: "a", strength: "0.9", name: "ND", text: "ND 0.9" },
            { filter: "b", strength: null, name: "Pol", text: "Pol" }
        ]
        const cell = make("FilterCell.qml", row("filters", value, null))

        tryVerify(() => texts(cell).includes("ND 0.9  ×"))
        verify(texts(cell).includes("Pol  ×"), texts(cell).join("|"))
    }

    function test_a_time_shows_the_clock_of_the_session() {
        const cell = make("TimeCell.qml", row("time", "2026-12-03T21:30:00+01:00", "21:30"))

        compare(cell.value, "21:30")
    }

    function test_a_time_not_set_shows_no_clock() {
        const cell = make("TimeCell.qml", row("time", null, null))

        compare(cell.value, "")
    }

    // A take's or splat's own time and a value typed in the new-setup sheet come as a stamp
    // without `shown`: the cell still shows its clock, and a day step keeps it.
    function test_a_stamp_without_shown_keeps_its_clock() {
        const cell = make("TimeCell.qml", row("time", "2026-12-03T21:30:00+01:00", null))
        let sent = null
        cell.commit.connect((value, owner) => { sent = value })

        compare(cell.value, "21:30")
        cell.step(1)
        compare(sent, "2026-12-04 21:30")
    }
}
