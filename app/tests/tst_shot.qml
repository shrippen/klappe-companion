import QtQuick
import QtTest
import Companion.Bridge

// LF-73: the sheet "Neue Einstellung" shows the shot of the plan and sends a typed one with the
// answers of the take it makes. Runs the app's own sheet against the test double of the bridge.
TestCase {
    name: "ShotChoice"
    width: 420
    height: 800
    when: windowShown

    readonly property var row: ({
        id: "shot", label: "Shot", short: null, value: "12.3", default_date: null,
        changed: false, gap: false, required: false, shown: null, pair: null,
        kind: { name: "text", text: "Text", unit: null, unit_first: false, options: [], lenses: [], filters: [] },
        suggestions: [{ value: "12.3", text: "12.3 Totale" }, { value: "12.4", text: "12.4" }]
    })

    // What the take screen gives the sheet: the shown day and the way to make changes.
    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property string takeId: ""
            property string shownTake: ""
            property int batch: 0

            function change(work) { work() }
        }
    }

    function init() {
        Vfx.shotRowJson = JSON.stringify(row)
        Vfx.shotSet = ""
        Vfx.shotSetFor = ""
        Vfx.madeWith = null
    }

    function cleanup() {
        Vfx.shotRowJson = "null"
        Vfx.takeViewJson = "null"
    }

    function makeSheet() {
        const start = createTemporaryObject(starter, this)
        const comp = Qt.createComponent("../qml/vfx/NewSetupSheet.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const sheet = createTemporaryObject(comp, this, { start: start, width: 420, height: 800 })
        verify(sheet, "sheet")
        sheet.open = true

        return sheet
    }

    // The proposal is the session's: the sheet sends no shot, and makes the take in one call.
    function test_the_proposal_is_left_to_the_session() {
        const sheet = makeSheet()

        sheet.go()

        verify(Vfx.madeWith !== null, "the take was made")
        verify(!("shot" in Vfx.madeWith), JSON.stringify(Vfx.madeWith))
        compare(Vfx.shotSetFor, "", "no second save")
    }

    function test_a_typed_shot_goes_with_the_answers() {
        const sheet = makeSheet()

        sheet.shotText = " 12.9 "
        sheet.shotTyped = true
        sheet.go()

        compare(Vfx.madeWith.shot, " 12.9 ")
        compare(Vfx.shotSetFor, "", "no second save")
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

    // The shot typed at one take goes to that take, also when the take changes before the
    // input ends.
    function test_a_typed_shot_stays_with_its_take() {
        Vfx.takeViewJson = JSON.stringify({
            id: "t1", day_id: "day-1", slate: { picture: "12", setup: "3", take: 1, label: "12/3 T1" },
            time: "2026-12-03T10:00:00+01:00", previous: null, setup_id: "s1", fields: [],
            setup_fields: [], shot: row, incomplete: false, changed_count: 0, warnings: []
        })
        const start = createTemporaryObject(starter, this, { shownTake: "t1" })
        const comp = Qt.createComponent("../qml/vfx/TakePane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const pane = createTemporaryObject(comp, this, { start: start, width: 420, height: 800 })
        verify(pane, "pane")
        pane.active = true
        tryVerify(() => pane.view !== null, 2000)

        const cell = itemWith(pane, "live")
        verify(cell, "shot cell")
        const field = itemWith(cell, "cursorPosition")
        verify(field, "shot field")
        field.forceActiveFocus()
        keyClick("X")
        start.shownTake = "t2"
        cell.save()

        compare(Vfx.shotSetFor, "t1")
    }

    // QA Q4-07: "14" typed into the picture "12" gave "1214".
    function test_a_digit_replaces_the_marked_picture() {
        const sheet = makeSheet()
        const picture = itemWith(sheet, "cursorPosition")
        picture.text = "12"

        mouseClick(picture)
        wait(50)
        keyClick("1")
        keyClick("4")

        compare(picture.text, "14")
    }

    // Types `text` into the shot field of the sheet and leaves it for the picture.
    function typeShot(sheet, text) {
        const cell = itemWith(sheet, "live")
        verify(cell, "shot cell")
        const field = itemWith(cell, "cursorPosition")
        // The sheet gives the picture the focus once it is open (a call later).
        wait(50)
        field.forceActiveFocus()
        tryVerify(() => field.activeFocus)
        field.selectAll()
        if (text === "") {
            keyClick(Qt.Key_Delete)
        }
        for (const key of text) {
            keyClick(key)
        }
        itemWith(sheet, "cursorPosition").forceActiveFocus()

        return field
    }

    // The field shows what will be saved: not the proposal again after leaving the field.
    function test_a_typed_shot_stays_shown() {
        const sheet = makeSheet()

        const field = typeShot(sheet, "99")

        compare(field.text, "99")
        sheet.go()
        compare(Vfx.madeWith.shot, "99")
    }

    // 99 typed over the proposal 12.3, then 12.3 typed again: that is a change back.
    function test_the_proposal_typed_again_is_saved() {
        const sheet = makeSheet()
        typeShot(sheet, "99")

        const field = typeShot(sheet, "12.3")

        compare(field.text, "12.3")
        sheet.go()
        compare(Vfx.madeWith.shot, "12.3")
    }

    function test_an_emptied_shot_stays_empty() {
        const sheet = makeSheet()

        const field = typeShot(sheet, "")

        compare(field.text, "")
        sheet.go()
        compare(Vfx.madeWith.shot, "")
    }
}
