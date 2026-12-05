import QtQuick
import QtTest
import Companion.Bridge

// NF-02: what is typed is saved 0.5 s after the last key, for the take it was typed for. A tap
// on another take before the timer fires must not move the text there. Runs the four input
// cells against the test double of the bridge.
TestCase {
    name: "Typing"
    width: 420
    height: 200

    SignalSpy {
        id: sent

        signalName: "commit"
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

    function make(file, row) {
        const comp = Qt.createComponent("../qml/vfx/" + file)
        compare(comp.status, Component.Ready, comp.errorString())
        const cell = createTemporaryObject(comp, this, { row: row, owner: "t1", width: 400 })
        verify(cell)
        sent.target = cell
        sent.clear()
        return cell
    }

    // Types `text`, switches to another take at once, and waits for the timer.
    function typeThenSwitch(cell, text) {
        const field = itemWith(cell, "cursorPosition")
        verify(field, "field")
        field.text = text
        field.textEdited()
        cell.owner = "t2"

        tryVerify(() => sent.count === 1, 2000, "saved by the timer")
        compare(sent.signalArguments[0][1], "t1", "for the take it was typed for")
        return sent.signalArguments[0][0]
    }

    function row(kind, value) {
        return { id: "f", label: "F", short: null, value: value, default_date: "2026-12-03",
                 changed: false, gap: false, kind: { name: kind, unit: "m", unit_first: false } }
    }

    function test_text_goes_to_the_take_it_was_typed_for() {
        compare(typeThenSwitch(make("TextCell.qml", row("text", "")), "Wand"), "Wand")
    }

    function test_number_goes_to_the_take_it_was_typed_for() {
        compare(typeThenSwitch(make("NumberCell.qml", row("number", null)), "2.4"), 2.4)
    }

    function test_distance_goes_to_the_take_it_was_typed_for() {
        compare(typeThenSwitch(make("DistanceCell.qml", row("distance", null)), "3"), 3)
    }

    function test_time_goes_to_the_take_it_was_typed_for() {
        compare(typeThenSwitch(make("TimeCell.qml", row("time", null)), "21:30"), "2026-12-03 21:30")
    }

    function test_leaving_the_field_saves_for_its_take() {
        const cell = make("TextCell.qml", row("text", ""))
        const field = itemWith(cell, "cursorPosition")
        field.text = "Tür"
        field.textEdited()
        cell.owner = "t2"
        field.editingFinished()

        compare(sent.count, 1)
        compare(sent.signalArguments[0][1], "t1")
    }
}
