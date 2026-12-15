import QtQuick
import QtTest
import Kante
import Companion.Bridge

// LF-14: focus from and to as distances. The pair shows each value with its own unit (an empty
// one with the project's), ∞ by its button, old focus text as it is (LF-18), and sends the
// bridge a number or "inf" for the field it belongs to. Runs the app's own PairCell against
// the test double of the bridge.
TestCase {
    name: "DistancePair"
    width: 420
    height: 200
    when: windowShown

    function distance(id, value) {
        // What the session adds beside the unit's name: its text.
        const withText = value !== null && typeof value === "object"
            ? Object.assign({ unit_text: Texts.t("ui.unit." + value.unit) }, value) : value
        return {
            id: id, label: id, short: null, value: withText, default_date: null,
            changed: false, gap: false, required: false, shown: null,
            kind: { name: "distance", text: "Entfernung", unit: "m", unit_text: Texts.t("ui.unit.m"), unit_first: false, options: [], lenses: [], filters: [] },
            suggestions: []
        }
    }

    function pair(from, to) {
        const row = distance("focus_start", from)
        row.pair = distance("focus_end", to)
        return row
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

    function make(row) {
        const comp = Qt.createComponent("../qml/vfx/PairCell.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const cell = createTemporaryObject(comp, stage.contentItem, { row: row, half: Qt.resolvedUrl("../qml/vfx/DistanceCell.qml"), width: 400 })
        verify(cell)
        tryVerify(() => cell.children[0].children.length > 0 && cell.implicitHeight > 0)
        return cell
    }

    // A window of its own: the test case is not shown, so nothing in it would count as visible.
    Window {
        id: stage

        width: 420
        height: 200
        visible: true
    }

    SignalSpy {
        id: sent

        signalName: "commitField"
    }

    function test_each_value_shows_its_own_unit() {
        const cell = make(pair({ reach: 8, unit: "ft" }, null))
        const shown = texts(cell)

        verify(shown.indexOf("8") >= 0, shown)
        verify(shown.indexOf(Texts.t("ui.unit.ft")) >= 0, "the value's unit: " + shown)
        verify(shown.indexOf(Texts.t("ui.unit.m")) >= 0, "the project's unit for the empty one: " + shown)
    }

    function test_infinity_shows_without_unit() {
        const cell = make(pair({ reach: "inf", unit: "m" }, { reach: 1.1, unit: "m" }))
        const shown = texts(cell)

        verify(shown.indexOf("∞") >= 0, shown)
        compare(shown.filter(t => t === Texts.t("ui.unit.m")).length, 1, "only the finite one has a unit: " + shown)
    }

    function test_the_infinity_button_and_a_typed_number_reach_the_right_field() {
        const cell = make(pair(null, null))
        sent.target = cell
        sent.clear()
        const halves = cell.children[0].children.filter(c => c.item !== undefined).map(c => c.item)
        compare(halves.length, 2)

        halves[1].infinite()
        halves[0].take(2.4)

        compare(sent.count, 2)
        compare(sent.signalArguments[0][0], "focus_end")
        compare(sent.signalArguments[0][1], "inf")
        compare(sent.signalArguments[1][0], "focus_start")
        compare(sent.signalArguments[1][1], 2.4)
    }

    function test_old_text_shows_as_it_is_and_a_number_replaces_it() {
        const cell = make(pair("Wand", null))
        sent.target = cell
        sent.clear()
        const halves = cell.children[0].children.filter(c => c.item !== undefined).map(c => c.item)
        const shown = texts(cell)

        verify(shown.indexOf("Wand") >= 0, shown)
        compare(shown.filter(t => t === Texts.t("ui.unit.m")).length, 1, "no unit beside old text: " + shown)

        halves[0].save()
        compare(sent.count, 0, "left as it was, nothing sent")

        halves[0].take(3)
        compare(sent.count, 1)
        compare(sent.signalArguments[0][1], 3)
    }

    function test_a_half_follows_a_change_of_kind() {
        const row = pair({ reach: 2, unit: "m" }, null)
        const cell = make(row)
        const textRow = JSON.parse(JSON.stringify(row))
        textRow.kind.name = "text"
        textRow.value = "Wand"
        textRow.pair.kind.name = "text"

        // The list picks the cell of the kind and hands it to the pair.
        cell.half = Qt.resolvedUrl("../qml/vfx/TextCell.qml")
        cell.row = textRow
        const halves = cell.children[0].children.filter(c => c.item !== undefined)

        tryVerify(() => halves[0].item.reach === undefined, 1000, "a text cell after the change")
        compare(halves[0].item.row.value, "Wand")
    }

    // The number field below `item`.
    function input(item) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.inputMethodHints !== undefined) {
                return child
            }
            const found = input(child)
            if (found) {
                return found
            }
        }
        return null
    }

    function test_typing_shows_the_unit_it_is_saved_in() {
        // A carried 8 ft in a project in m: what is typed counts in m (LF-14).
        const cell = make(pair({ reach: 8, unit: "ft" }, null))
        const halves = cell.children[0].children.filter(c => c.item !== undefined).map(c => c.item)
        verify(texts(halves[0]).indexOf(Texts.t("ui.unit.ft")) >= 0, "the value's unit at rest")

        stage.requestActivate()
        const field = input(halves[0])
        field.forceActiveFocus()
        tryVerify(() => halves[0].focused, 2000, "the field has the focus")
        verify(texts(halves[0]).indexOf(Texts.t("ui.unit.ft")) >= 0, "only looked at: still its own unit")
        field.text = "1"
        field.textEdited()

        const shown = texts(halves[0])
        verify(shown.indexOf(Texts.t("ui.unit.m")) >= 0, "the project's unit while typing: " + shown)
        verify(shown.indexOf(Texts.t("ui.unit.ft")) < 0, "not the carried one: " + shown)
    }

    function test_the_same_number_typed_in_another_unit_is_saved() {
        // A carried 8 ft in a project in m; "8" typed beside "m" means 8 m.
        const cell = make(pair({ reach: 8, unit: "ft" }, null))
        sent.target = cell
        sent.clear()
        const half = cell.children[0].children.filter(c => c.item !== undefined)[0].item
        const field = input(half)

        half.save()
        compare(sent.count, 0, "focus in and out without typing changes nothing")

        field.text = "8"
        field.textEdited()
        half.save()
        compare(sent.count, 1, "typed over the carried unit")
        compare(sent.signalArguments[0][1], 8)
    }

    function test_typing_over_infinity_shows_the_unit() {
        const cell = make(pair({ reach: "inf", unit: "m" }, null))
        const half = cell.children[0].children.filter(c => c.item !== undefined)[0].item
        stage.requestActivate()
        const field = input(half)
        field.forceActiveFocus()
        tryVerify(() => half.focused, 2000, "the field has the focus")
        field.text = "3"
        field.textEdited()

        verify(texts(half).indexOf(Texts.t("ui.unit.m")) >= 0, "the unit while typing: " + texts(half))
    }

    // NF-04: a button for gloves, 48 dp at least, and still inside its cell.
    function test_the_infinity_button_is_big_enough_and_fits_the_cell() {
        const cell = make(pair(null, null))
        const buttons = []
        const find = item => {
            for (const child of item.children) {
                if (child.objectName === "infinityButton") {
                    buttons.push(child)
                }
                find(child)
            }
        }
        find(cell)
        compare(buttons.length, 2)

        // A narrow cell: the button stays whole inside it.
        cell.width = 220
        for (const button of buttons) {
            verify(button.width >= KanteStyle.unit(48) && button.height >= KanteStyle.unit(48), button.width + " x " + button.height)
            const at = button.mapToItem(cell, 0, 0)
            verify(at.y >= 0 && at.y + button.height <= cell.height, "inside the cell: y " + at.y + ", cell " + cell.height)
            verify(at.x >= 0 && at.x + button.width <= cell.width, "inside the cell: x " + at.x + ", cell " + cell.width)
        }
    }
}
