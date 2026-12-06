import QtQuick
import QtQuick.Window
import QtTest
import Companion.Bridge

// The take page puts each field into the group of its kind: checks and yes/no, lens and
// filter, choices, numbers and distances, texts and times. A field in no group would not show.
TestCase {
    name: "TakeGroups"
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
            property string takeId: "t1"
            property string shownTake: takeId
            property int batch: 0

            function change(work) { work() }
        }
    }

    function row(id, kind) {
        return { id: id, label: id, kind: { name: kind, options: [], lenses: [], filters: [] }, value: null, changed: false, gap: false,
            required: false, suggestions: [] }
    }

    function view(kinds) {
        return JSON.stringify({
            id: "t1", day_id: "day-1", slate: { picture: "12", setup: "3", take: 1, label: "12/3 T1" },
            time: "2026-12-03T10:00:00+01:00", previous: null, next: null, last: null,
            setup_id: "s1", fields: kinds.map(k => row("f_" + k, k)), setup_fields: [], shot: null,
            splat: null, incomplete: false, warnings: []
        })
    }

    function cleanup() {
        Vfx.takeViewJson = "null"
    }

    function idsOf(model) {
        const ids = []
        for (let i = 0; i < model.count; ++i) {
            ids.push(model.get(i).fid)
        }

        return ids
    }

    function test_every_kind_lands_in_its_group() {
        const kinds = ["check", "yes_no", "lens", "filter", "choice", "number", "distance", "text", "time"]
        Vfx.takeViewJson = view(kinds)
        const start = createTemporaryObject(starter, this)
        const comp = Qt.createComponent("../qml/vfx/TakePane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const pane = createTemporaryObject(comp, stage.contentItem, { start: start, width: 420, height: 800 })
        verify(pane)
        pane.active = true
        tryVerify(() => pane.view !== null, 2000)

        const groups = pane.groups.map(g => idsOf(g.model))
        compare(groups, [
            ["f_check", "f_yes_no"],
            ["f_lens", "f_filter"],
            ["f_choice"],
            ["f_number", "f_distance"],
            ["f_text", "f_time"]
        ])
    }
}
