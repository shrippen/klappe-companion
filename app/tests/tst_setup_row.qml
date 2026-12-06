import QtQuick
import QtTest
import Companion.Bridge

// The sheet "Neue Einstellung" shows an answer not yet saved as the session builds its row
// (`Vfx.setupRow`): the clock of a time, the text of a filter. Runs the app's own sheet against
// the test double of the bridge.
TestCase {
    name: "SetupRow"
    width: 420
    height: 800
    when: windowShown

    function field(id, kind, value, shown) {
        return {
            id: id, label: id, short: null, value: value, default_date: "2026-12-03",
            changed: false, gap: false, required: false, shown: shown, pair: null,
            suggestions: [],
            kind: {
                name: kind, text: kind, unit: null, unit_first: false, options: [], lenses: [],
                filters: [{ id: "nd", name: "ND", strengths: ["0.9"] }]
            }
        }
    }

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
        Vfx.setupFields = [field("zeit", "time", null, null), field("vorsatz", "filter", null, null)]
        Vfx.setupRows = {
            zeit: field("zeit", "time", "2026-12-03T21:30:00+01:00", "21:30"),
            vorsatz: field("vorsatz", "filter", [{ filter: "nd", strength: "0.9", name: "ND", text: "ND 0.9" }], null)
        }
        Vfx.madeWith = null
    }

    function cleanup() {
        Vfx.setupFields = []
        Vfx.setupRows = ({})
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

    function texts(item) {
        let found = []
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.visible && typeof child.text === "string") {
                found.push(child.text)
            }
            found = found.concat(texts(child))
        }
        return found
    }

    // "jetzt" on a time: the cell shows the session's clock and date, and a day step works.
    function test_now_shows_the_clock_and_steps_a_day() {
        const sheet = makeSheet()
        let cell = null
        tryVerify(() => (cell = itemWith(sheet, "defaultDate")) !== null, 2000)

        cell.commit("now", "")
        tryVerify(() => (cell = itemWith(sheet, "defaultDate")).value === "21:30", 2000)
        compare(cell.date, "2026-12-03")

        cell.step(1)

        compare(sheet.pending.zeit, "2026-12-04 21:30")
    }

    function test_a_chosen_filter_shows_the_text_of_the_session() {
        const sheet = makeSheet()
        let cell = null
        tryVerify(() => (cell = itemWith(sheet, "pickedFilter")) !== null, 2000)

        cell.add("nd", "0.9")

        tryVerify(() => texts(sheet).includes("ND 0.9  ×"), 2000, texts(sheet).join("|"))
    }
}
