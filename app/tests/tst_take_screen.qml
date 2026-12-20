import QtQuick
import QtQuick.Window
import QtTest
import Kante
import Companion.Bridge

// LF-15: a take with the standard fields fits one screen. The stage is what the Pixel 4 leaves the
// take page (393 x 832 dp, less the system's bars, the page's head and the tabs). Measured there on
// 20.12.2026: the fields ran about 400 dp past the end.
TestCase {
    name: "TakeScreen"
    width: 393
    height: 665
    when: windowShown

    Window {
        id: stage

        width: 393
        height: 665
        visible: true
    }

    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property string takeId: "t2"
            property string shownTake: takeId
            property bool typing: false
            property var day: ({ takes: [], close: { state: "never", text: "" } })

            function change(work) { work() }
        }
    }

    function field(id, label, kind, group, value, more) {
        const whole = ["yes_no", "choice", "lens", "filter", "time"].includes(kind)
        return {
            id: id, label: label, short: null, value: value, default_date: null, changed: false, gap: false,
            required: false, shown: null, pair: null, suggestions: [], carried: false,
            kind: Object.assign({ name: kind, text: "", unit: null, unit_first: false, options: [], lenses: [],
                filters: [], group: group, whole_row: whole }, more)
        }
    }

    // Labels as the catalogue has them, all that can stand in a small cell.
    readonly property var names: ["ISO", "Kelvin", "FPS", "Shutter", "Blende", "Aperture", "Höhe", "Height"]

    function initTestCase() {
        KanteStyle.kind = KanteStyle.Kind.Kante     // as the app is (Main.qml)
    }

    // The standard template and filters with one lens, as the session gives them.
    function standard() {
        const focus = field("focus_start", "Fokus", "distance", "numbers", null, { unit: "m", unit_text: "m" })
        focus.pair = field("focus_end", "bis", "distance", "numbers", null, { unit: "m", unit_text: "m" })
        return [
            field("tripod", "Stativ", "check", "checks", false),
            field("osmo", "Osmo lief", "check", "checks", false),
            field("pattern", "Muster drin", "check", "checks", false),
            field("lens", "Objektiv", "lens", "lens", "l1", { lenses: [{ id: "l1", name: "MP 50" }] }),
            field("filter", "Filter", "filter", "lens", [], { filters: ["ND", "Black Pro-Mist", "Pol"].map(name => ({ id: name, name: name, strengths: [] })) }),
            field("ring", "Fokusring", "choice", "choices", null,
                  { options: [{ value: "band", text: "Band" }, { value: "engraved", text: "Gravur" }] }),
            field("iso", "ISO", "number", "numbers", 800),
            field("kelvin", "Kelvin", "number", "numbers", 5600, { unit: "K" }),
            field("fps", "FPS", "number", "numbers", 24, { unit: "fps" }),
            field("shutter", "Shutter", "text", "numbers", "180°"),
            field("aperture", "Blende", "number", "numbers", 4, { unit: "f/", unit_first: true }),
            focus
        ]
    }

    function pane(fields, warnings) {
        Vfx.takeViewJson = JSON.stringify({
            id: "t2", day_id: "day-1", slate: { picture: "12", setup: "1", take: 4, label: "12/1 T4" },
            time: "2026-12-03T10:00:00+01:00", time_text: "10:00", previous: "t1", next: null, last: null,
            like: "Wie Take 3", setup_id: "s1", fields: fields ?? standard(),
            setup_fields: [field("hdri", "HDRI mitgenommen?", "yes_no", "checks", false)], shot: null,
            splat: field("splat", "Scan", "choice", "choices", "s1", { options: [{ value: "s1", text: "S1 · Saal Nord" }] }),
            incomplete: false, changed_count: 0, warnings: warnings ?? [], media: [], changed_by: "Zuletzt: VFX · 11:42"
        })
        const comp = Qt.createComponent("../qml/vfx/TakePane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const made = createTemporaryObject(comp, stage.contentItem, { start: createTemporaryObject(starter, this), width: stage.width, height: stage.height })
        made.active = true
        tryVerify(() => made.view !== null, 2000)
        return made
    }

    // Where the row with this label ends.
    function end(made, label) {
        const body = findChild(made, "takeFields").contentItem
        const item = named(body, label)
        return item ? item.mapToItem(body, 0, item.height).y : 0
    }

    function named(item, text) {
        for (const child of item.children) {
            const found = child.text === text ? child : named(child, text)
            if (found) {
                return found
            }
        }
        return null
    }

    function cleanup() {
        Vfx.takeViewJson = "null"
    }

    function test_the_standard_fields_need_no_scrolling() {
        const made = pane()
        const list = findChild(made, "takeFields")
        tryVerify(() => end(made, "HDRI mitgenommen?") > 300, 2000, "the fields are laid out")
        wait(100)

        const last = end(made, "HDRI mitgenommen?")
        verify(last <= list.height, "the fields end at " + last + " of " + list.height)
    }

    // The tripod asks for the height: then the take's own fields fit, the question of its setup,
    // asked with the setup already, lies below.
    function test_with_the_tripod_the_fields_of_the_take_fit() {
        const height = field("height", "Höhe", "number", "numbers", 142, { unit: "cm" })
        const made = pane(standard().concat([height]))
        const list = findChild(made, "takeFields")
        tryVerify(() => end(made, "Höhe") > 300, 2000, "the fields are laid out")
        wait(100)

        const cell = KanteStyle.unit(48)
        const last = Math.max(end(made, "Höhe"), end(made, "Fokus")) + cell / 2
        verify(last <= list.height, "the fields end at " + last + " of " + list.height)
    }

    // Android's style gives a field room above and below its text; in a cell it cut the value.
    function test_a_value_has_the_height_of_its_text() {
        const body = findChild(pane(), "takeFields").contentItem
        tryVerify(() => named(body, "24") !== null, 2000)
        wait(100)

        for (const value of ["800", "180°"]) {
            const input = named(body, value)
            verify(input.height >= input.contentHeight, value + ": " + input.contentHeight + " in " + input.height)
            compare(input.topPadding + input.bottomPadding, 0, value)
        }
    }

    // "Focus ring…" twice is two fields nobody can tell apart; with the sign for changed beside it.
    function test_every_label_is_whole() {
        const long = ["Fokusring Durchmesser", "Fokusring Strich", "Focus ring diameter", "Focus ring stroke"]
        const made = pane(names.concat(long).map((name, i) =>
            Object.assign(field("f" + i, name, "number", "numbers", 1, {}), { changed: true })))
        const body = findChild(made, "takeFields").contentItem
        tryVerify(() => named(body, long[3]) !== null, 2000)
        wait(100)

        for (const name of names.concat(long)) {
            const label = named(body, name)
            verify(!label.truncated, name + ": " + label.implicitWidth + " in " + label.width)
        }
        compare(named(body, "ISO").mapToItem(body, 0, 0).y, named(body, "FPS").mapToItem(body, 0, 0).y, "four in a row")
    }

    // A template may keep one focus field: its number stands beside the button for infinity.
    function test_a_distance_alone_is_whole() {
        const focus = field("focus_start", "Fokus", "distance", "numbers", { reach: 2.4, unit: "m", unit_text: "m" },
            { unit: "m", unit_text: "m" })
        const body = findChild(pane([field("iso", "ISO", "number", "numbers", 800, {}), focus]), "takeFields").contentItem
        tryVerify(() => named(body, "Fokus") !== null, 2000)
        wait(100)

        verify(!named(body, "Fokus").truncated, "the label")
        const input = named(body, Texts.number(2.4))
        verify(input.width >= input.contentWidth, "the number: " + input.contentWidth + " in " + input.width)
    }

    // NF-04: tighter, but no target below 48 dp.
    function test_the_targets_stay_large() {
        const made = pane()
        for (const name of ["takePrevious", "takeNumber", "takeNext", "infinityButton"]) {
            const target = findChild(made, name)
            verify(target.width >= KanteStyle.unit(48) && target.height >= KanteStyle.unit(48), name)
        }
    }
}
