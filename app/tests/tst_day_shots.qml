import QtQuick
import QtQuick.Window
import QtTest
import Companion.Bridge

// LF-77: the Offen tab shows the VFX shots of the day above the open points: number, effect,
// needs, takes, state, HDRI; or the note that says why there are none.
TestCase {
    name: "DayShots"
    width: 420
    height: 800
    when: windowShown

    readonly property var shots: [
        { id: "s12-1", number: "12.1", name: "Fenster", effect: "Nebel", points: ["Clean Plate", "HDRI"],
            takes_today: 2, takes_total: 3, takes_text: "2 heute · 3 gesamt", state: "shot",
            state_text: "gedreht", hdri: true },
        { id: "s12-3", number: "12.3", name: "", effect: "", points: ["Green-/Bluescreen"],
            takes_today: 0, takes_total: 0, takes_text: "0 heute · 0 gesamt", state: "open",
            state_text: "offen", hdri: false }
    ]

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

            function jump(kind, id) {}
        }
    }

    function cleanup() {
        Vfx.dayShotsJson = "{\"note\":null,\"shots\":[]}"
    }

    function makePane() {
        const start = createTemporaryObject(starter, this)
        const comp = Qt.createComponent("../qml/vfx/OpenPane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        tryVerify(() => stage.visible, 2000)
        const pane = createTemporaryObject(comp, stage.contentItem, { start: start, width: 420, height: 800 })
        verify(pane, "pane")
        pane.active = true

        return pane
    }

    // The texts of all Text items below `item`.
    function texts(item, found) {
        const kids = item.contentItem ? [item.contentItem] : item.children
        for (let i = 0; i < kids.length; i++) {
            const child = kids[i]
            if (child.text !== undefined && child.visible) {
                found.push(child.text)
            }
            texts(child, found)
        }
        return found
    }

    function test_shots_show_number_effect_needs_takes_and_state() {
        Vfx.dayShotsJson = JSON.stringify({ note: null, shots: shots })
        const pane = makePane()

        compare(pane.shotsView.shots.length, 2)
        const all = texts(pane, [])
        verify(all.includes("12.1 · Fenster"))
        verify(all.includes("Nebel"))
        verify(all.includes("ui.shots.needs Clean Plate, HDRI"))
        verify(all.includes("2 heute · 3 gesamt"))
        verify(all.includes("gedreht"))
        verify(all.includes("offen"))
        verify(all.includes("ui.shots.hdri"))
        verify(all.includes("12.3"))
    }

    function test_only_a_shot_with_hdri_shows_the_mark() {
        Vfx.dayShotsJson = JSON.stringify({ note: null, shots: [shots[1]] })
        const pane = makePane()

        verify(!texts(pane, []).includes("ui.shots.hdri"))
    }

    function test_the_note_stands_for_an_empty_list() {
        Vfx.dayShotsJson = JSON.stringify({ note: "Verknüpfe das Klappe-Projekt.", shots: [] })
        const pane = makePane()

        const all = texts(pane, [])
        verify(all.includes("Verknüpfe das Klappe-Projekt."))
        verify(all.includes("ui.open.none"))
    }

    // QA Q4-15: the note named a place nobody found; the way there is a button.
    function test_a_project_without_link_offers_it() {
        Vfx.dayShotsJson = JSON.stringify({ note: "Noch keines verknüpft.", linkable: true, shots: [] })
        verify(findChild(makePane(), "linkKlappe").visible)

        Vfx.dayShotsJson = JSON.stringify({ note: "Keine Shots.", linkable: false, shots: [] })
        verify(!findChild(makePane(), "linkKlappe").visible)
    }
}
