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
    readonly property var names: ["ISO", "Farbtemp.", "Kelvin", "FPS", "Shutter", "Blende", "Aperture", "Höhe", "Height"]

    function initTestCase() {
        KanteStyle.kind = KanteStyle.Kind.Kante     // as the app is (Main.qml)
    }

    // The standard template with one lens and the tripod up, as the session gives it.
    function standard() {
        const focus = field("focus_start", "Fokus", "distance", "numbers", null, { unit: "m", unit_text: "m" })
        focus.pair = field("focus_end", "bis", "distance", "numbers", null, { unit: "m", unit_text: "m" })
        return [
            field("tripod", "Stativ", "check", "checks", true),
            field("osmo", "Osmo lief", "check", "checks", false),
            field("pattern", "Muster drin", "check", "checks", false),
            field("lens", "Objektiv", "lens", "lens", "l1", { lenses: [{ id: "l1", name: "MP 50" }] }),
            field("filter", "Filter", "filter", "lens", [], { filters: [{ id: "f1", name: "ND", strengths: ["0.3"] }] }),
            field("ring", "Fokusring", "choice", "choices", null,
                  { options: [{ value: "band", text: "Band" }, { value: "engraved", text: "Gravur" }] }),
            field("iso", "ISO", "number", "numbers", 800),
            field("kelvin", "Farbtemp.", "number", "numbers", 5600, { unit: "K" }),
            field("fps", "FPS", "number", "numbers", 24, { unit: "fps" }),
            field("shutter", "Shutter", "text", "numbers", "180°"),
            field("aperture", "Blende", "number", "numbers", 4, { unit: "f/", unit_first: true }),
            focus,
            field("height", "Höhe", "number", "numbers", 142, { unit: "cm" })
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

    // The end of the question about the HDRI, the last of the standard fields.
    function end(made) {
        const body = findChild(made, "takeFields").contentItem
        const question = named(body, "HDRI mitgenommen?")
        return question ? question.mapToItem(body, 0, question.height).y : 0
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

    function test_the_standard_fields_need_no_scrolling_data() {
        return [
            { tag: "plain", warnings: [] },
            { tag: "two warnings", warnings: ["Lichtsprung zum vorigen Take", "Tag/Nacht-Wechsel seit dem letzten Splat"] }
        ]
    }

    function test_the_standard_fields_need_no_scrolling(data) {
        const made = pane(standard(), data.warnings)
        const list = findChild(made, "takeFields")
        tryVerify(() => end(made) > 300, 2000, "the fields are laid out")
        wait(100)

        verify(end(made) <= list.height, "the fields end at " + end(made) + " of " + list.height)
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

    // NF-04: tighter, but no target below 48 dp.
    function test_the_targets_stay_large() {
        const made = pane()
        for (const name of ["takePrevious", "takeNumber", "takeNext", "infinityButton"]) {
            const target = findChild(made, name)
            verify(target.width >= KanteStyle.unit(48) && target.height >= KanteStyle.unit(48), name)
        }
    }
}
