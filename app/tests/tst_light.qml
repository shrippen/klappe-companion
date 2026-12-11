import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform
import Kante

// The light module: opened without a project, the meter from the first frame to the kept
// measurement, the grey card, and what it says when something fails.
TestCase {
    name: "Light"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function measured(notes) {
        return JSON.stringify({ stops: Array(768).fill(0.1), columns: 32, profile: Array(32).fill({ low: -0.4, mid: 0, high: 0.3 }),
            even: "84 %", even_tier: "check", low: "−0,9", high: "+0,4", key: "−0,7", key_tier: "good", notes: notes })
    }

    function home(extra) {
        return JSON.stringify(Object.assign({ distance: "", distance_note: "", card: "", done: 0, items: [],
            checks: [{ id: "folds", name: "Stoff ohne Falten", done: false }] }, extra))
    }

    function init() {
        Shell.homeProjects = []
        Light.calls = []
        Light.failKey = ""
        Light.homeJson = home({})
        Light.measureJson = measured([])
        Light.responseJson = JSON.stringify({ usable: true, note: "" })
        FixedCamera.calls = []
        FixedCamera.locked = false
        FixedCamera.error = ""
        FixedCamera.available = true
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.settled, 45000)
    }

    function cleanup() {
        while (win.pageStack.depth > 1) {
            win.pageStack.pop()
        }
    }

    function find(name) {
        return findChild(win.pageStack.currentItem, name)
    }

    function openHome() {
        mouseClick(findChild(win.pageStack.get(0), "toolTile"))
        tryVerify(() => win.pageStack.currentItem === win.pages.items["licht/HomePage"], 2000)
    }

    function openMeter() {
        openHome()
        win.pageStack.currentItem.measure()
        tryCompare(win.pageStack.currentItem, "objectName", "measurePage", 2000)
        waitForRendering(win.contentItem)
    }

    function texts(name) {
        const found = []
        const walk = item => {
            for (const child of item.children) {
                if (child.objectName === name) {
                    found.push(child.text)
                }
                walk(child)
            }
        }
        walk(win.pageStack.currentItem)
        return found
    }

    function test_opens_without_a_project() {
        compare(win.pageStack.get(0).empty, true)
        openHome()
        verify(win.pageStack.currentItem.view.checks.length === 1)
    }

    function test_the_meter_measures_and_keeps() {
        openMeter()
        compare(FixedCamera.calls.join(), "open")
        verify(find("meterNote").visible, "the exposure is being set")
        verify(!find("keepButton").enabled)

        FixedCamera.locked = true
        FixedCamera.response("{}", "{}")
        Light.measureJson = measured(["Links 0,9 Blenden zu dunkel"])
        FixedCamera.frame("f1")
        verify(!find("meterNote").visible)
        verify(find("wallColor").visible)
        compare(texts("wallNote").join(), "! Links 0,9 Blenden zu dunkel")

        find("keepButton").clicked()
        compare(Light.calls.join(), "keep:wall-1.jpg")
        verify(find("meterAnswer").visible)
    }

    function test_the_views_show_one_thing_each() {
        openMeter()
        FixedCamera.locked = true
        FixedCamera.frame("f1")
        find("meterViews").activated(1)
        verify(find("wallWave").visible && !find("wallColor").visible)
        find("meterViews").activated(2)
        verify(!find("wallWave").visible && !find("wallColor").visible)
    }

    function test_the_card_takes_the_last_frame() {
        openMeter()
        FixedCamera.locked = true
        FixedCamera.frame("f1")
        find("cardButton").clicked()
        verify(find("cardFrame").visible && !find("wallColor").visible)
        FixedCamera.frame("f2")

        Light.failKey = "ui.error.card_uneven"
        find("keepButton").clicked()
        verify(find("cardFrame").visible, "the card is still to be measured")
        compare(find("meterAnswer").text, "! " + Texts.t("ui.error.card_uneven"))
        tryVerify(() => win.errorSeen, 1000, "told on the page, not in the window's bar")

        Light.failKey = ""
        find("keepButton").clicked()
        verify(!find("cardFrame").visible)
        compare(Light.calls.join(), "card:f2,card:f2")
    }

    // The check fails now and then while the light or the phone moves (Pixel 4, 11.12.2026).
    function test_a_failed_check_is_tried_again() {
        openMeter()
        const relocks = () => FixedCamera.calls.filter(c => c === "relock").length
        Light.responseJson = JSON.stringify({ usable: false, note: "unsicher" })
        for (let i = 1; i <= 2; ++i) {
            FixedCamera.response("{}", "{}")
            tryVerify(() => relocks() === i, 1000, "relocks: " + relocks())
        }
        FixedCamera.response("{}", "{}")
        wait(50)
        compare(relocks(), 2, "then it is said")
        FixedCamera.frame("f1")
        compare(texts("wallNote").join(), "! unsicher")
    }

    function test_a_camera_that_bends_says_so() {
        openMeter()
        Light.responseJson = JSON.stringify({ usable: true, note: "unsicher" })
        FixedCamera.response("{}", "{}")
        FixedCamera.locked = true
        FixedCamera.frame("f1")
        compare(texts("wallNote").join(), "! unsicher")
    }

    function test_no_light_and_no_camera_are_named() {
        openMeter()
        FixedCamera.locked = true
        Light.measureJson = "null"
        FixedCamera.frame("f1")
        compare(find("meterNote").text, Texts.t("ui.light.no_light"))
        verify(!find("keepButton").enabled)
        FixedCamera.error = "ui.error.camera_fixed"
        compare(find("meterNote").text, Texts.t("ui.error.camera_fixed"))
    }

    // On the Pixel 4 "Graukarte" and "Neu einstellen" were cut side by side: in its larger type the
    // longer one takes 160 units.
    function test_the_buttons_have_room_for_their_words() {
        win.width = 392
        win.height = 829
        openMeter()
        for (const name of ["cardButton", "relockButton", "keepButton"]) {
            verify(find(name).width >= KanteStyle.unit(160), name + ": " + find(name).width)
        }
    }

    // NF-04: 48 dp at least.
    function test_the_meter_is_easy_to_hit() {
        openMeter()
        for (const name of ["meterViews", "cardButton", "relockButton", "keepButton"]) {
            verify(find(name).height >= KanteStyle.unit(48), name + ": " + find(name).height)
        }
    }

    function test_leaving_closes_the_camera() {
        openMeter()
        win.pageStack.pop()
        tryVerify(() => FixedCamera.calls.includes("close"), 2000)
    }

    // The page left is destroyed later: it must not close the camera its successor opened.
    function test_reopened_at_once_the_camera_stays_open() {
        for (const pause of [0, 50, 300]) {
            FixedCamera.calls = []
            openMeter()
            win.pageStack.pop()
            wait(pause)
            win.pageStack.currentItem.measure()
            wait(1000)
            compare(FixedCamera.calls.join(), "open,close,open", "after " + pause + " ms")
            win.pageStack.pop(win.pageStack.get(0))
            wait(800)
        }
    }

    function test_the_distance_is_kept_once_typed() {
        openHome()
        const field = find("distanceField")
        field.forceActiveFocus()
        field.text = "2,4"
        field.textEdited()
        tryCompare(Light, "calls", ["distance:2,4"], 2000)
        field.focus = false
        compare(Light.calls.length, 1, "leaving the field saves nothing twice")
    }

    function test_a_kept_measurement_opens_and_goes() {
        Light.homeJson = home({ items: [{ id: "m1", name: "Setup 1", time_text: "14:20", even: "84 %", tier: "check" }] })
        const view = JSON.parse(measured([]))
        Light.measurements = { m1: JSON.stringify(Object.assign(view, { id: "m1", name: "Setup 1", time_text: "14:20", key_note: "", unsure_note: "",
            distance: "2,4 m", distance_tier: "good", checks: [], picture: null })) }
        openHome()
        find("lightItem").clicked()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["licht/MeasurementPage"], 2000)
        compare(win.pageStack.currentItem.title, "Setup 1")
        compare(find("wallColor").values.length, 768)
    }
}
