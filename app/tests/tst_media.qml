import QtQuick
import QtQuick.Window
import QtTest
import Companion.Bridge
import Companion.Platform

// LF-79: photos and voice notes on a take or splat. "Foto" opens the camera page, a captured
// photo is made ready and attached, the media show as chips, a tap opens one, delete can be taken
// back, and only a take has a voice note.
TestCase {
    id: tc
    name: "Media"
    width: 420
    height: 800
    when: windowShown

    readonly property var photo: ({ id: "m1", kind: "photo", file: "/data/medien/m1.jpg", time: "2026-12-03T10:41:00+01:00" })
    readonly property var voice: ({ id: "m2", kind: "voice", file: "/data/medien/m2.m4a", time: "2026-12-03T10:42:00+01:00" })
    readonly property var lost: ({ id: "m3", kind: "photo", file: null, time: "2026-12-03T10:43:00+01:00" })

    Window {
        id: stage

        width: 420
        height: 800
        visible: true
    }

    function init() {
        Capture.canCapture = true
        Capture.recording = false
        Capture.error = ""
        Capture.calls = []
        Platform.opened = []
        Platform.openable = true
        Vfx.mediaCalled = []
        Vfx.photoPrepared = []
        Vfx.photoOk = true
    }

    function make(props) {
        const comp = Qt.createComponent("../qml/vfx/MediaStrip.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        tryVerify(() => stage.visible, 2000)
        const strip = createTemporaryObject(comp, stage.contentItem, Object.assign({ width: 420, owner: "t1" }, props))
        verify(strip, "strip")

        return strip
    }

    function named(item, name, found) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.objectName === name) {
                found.push(child)
            }
            named(child, name, found)
        }
        return found
    }

    function one(item, name) {
        const found = named(item, name, [])
        verify(found.length > 0, name)
        return found[0]
    }

    function test_the_chips_show_each_medium() {
        const strip = make({ media: [photo, voice, lost], voice: true })

        const chips = named(strip, "mediaChip", [])
        compare(chips.length, 3)
        const names = named(strip, "mediaOpen", []).map(c => c.accessibleName)
        compare(names[0], "ui.media.chip_photo")
        verify(names[2].indexOf("ui.media.missing") >= 0, names[2])
    }

    function test_a_tap_on_a_chip_opens_its_file() {
        const strip = make({ media: [photo, voice], voice: true })

        const opens = named(strip, "mediaOpen", [])
        opens[1].clicked()

        compare(Platform.opened, ["/data/medien/m2.m4a", "audio/mp4"])
    }

    function test_a_missing_file_opens_nothing() {
        const strip = make({ media: [lost] })

        one(strip, "mediaOpen").clicked()

        compare(Platform.opened, [])
    }

    function test_no_app_for_the_file_is_said() {
        Platform.openable = false
        const strip = make({ media: [photo] })

        one(strip, "mediaOpen").clicked()

        tryCompare(one(strip, "mediaNote"), "visible", true)
    }

    function test_delete_asks_the_bridge_and_undo_restores() {
        const strip = make({ media: [photo] })

        one(strip, "mediaRemove").clicked()
        compare(Vfx.mediaCalled, ["remove", "m1"])
        const toast = strip.undo
        tryCompare(toast, "shown", true)

        toast.actionTriggered()
        compare(Vfx.mediaCalled, ["restore", "m1"])
    }

    function test_voice_only_on_a_take() {
        const take = make({ voice: true })
        const splat = make({ voice: false })

        compare(one(take, "voiceButton").visible, true)
        compare(one(splat, "voiceButton").visible, false)
    }

    function test_no_voice_without_a_microphone() {
        Capture.canCapture = false
        const take = make({ voice: true })

        compare(one(take, "voiceButton").visible, false)
    }

    function test_a_voice_note_is_recorded_and_attached() {
        const strip = make({ voice: true })

        one(strip, "voiceButton").clicked()
        compare(Capture.calls, ["startVoice"])
        compare(one(strip, "recordingTime").visible, true)
        compare(one(strip, "photoButton").visible, false)

        one(strip, "stopButton").clicked()
        Capture.voiceTaken("voice-1.m4a")

        compare(Vfx.mediaCalled, ["attach", "t1", "voice", "voice-1.m4a"])
        compare(one(strip, "recordingTime").visible, false)
    }

    function test_the_voice_note_goes_to_the_take_it_began_on() {
        const strip = make({ voice: true })

        one(strip, "voiceButton").clicked()
        strip.owner = "t2"
        Capture.voiceTaken("voice-1.m4a")

        compare(Vfx.mediaCalled, ["attach", "t1", "voice", "voice-1.m4a"])
    }

    function test_a_refused_microphone_is_said() {
        const strip = make({ voice: true })

        one(strip, "voiceButton").clicked()
        Capture.failed("ui.error.mic_denied")

        compare(one(strip, "mediaNote").text, "ui.error.mic_denied")
    }

    function test_a_photo_goes_through_the_camera_page() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        const host = win.pageStack.currentItem
        const strip = createTemporaryObject(Qt.createComponent("../qml/vfx/MediaStrip.qml"), host, { owner: "t1", width: 420 })
        verify(strip, "strip")
        const depth = win.pageStack.depth

        one(strip, "photoButton").clicked()
        tryCompare(win.pageStack, "depth", depth + 1, 2000)
        compare(win.pageStack.currentItem.objectName, "cameraPage")
        compare(Capture.calls.indexOf("openCamera") >= 0, true)

        Capture.photoTaken("photo-1.jpg", "{\"make\":\"Google\"}")

        tryCompare(win.pageStack, "depth", depth, 3000)
        compare(Vfx.photoPrepared, ["photo-1.jpg", "{\"make\":\"Google\"}"])
        compare(Vfx.mediaCalled, ["attach", "t1", "photo", "photo-1.jpg"])
        tryVerify(() => Capture.calls.indexOf("closeCamera") >= 0, 2000)
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
    }

    function test_a_photo_that_cannot_be_made_ready_is_not_attached() {
        const comp = Qt.createComponent("../qml/Main.qml")
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        const host = win.pageStack.currentItem
        const strip = createTemporaryObject(Qt.createComponent("../qml/vfx/MediaStrip.qml"), host, { owner: "t1", width: 420 })
        Vfx.photoOk = false

        one(strip, "photoButton").clicked()
        Capture.photoTaken("photo-1.jpg", "{}")

        tryCompare(Vfx, "photoPrepared", ["photo-1.jpg", "{}"], 2000)
        wait(300)
        compare(Vfx.mediaCalled, [])
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
    }

    function test_the_desktop_picks_a_file_instead_of_the_camera() {
        Capture.canCapture = false
        const strip = make({})

        compare(one(strip, "photoButton").visible, true)
        compare(one(strip, "voiceButton").visible, false)
    }

    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property string takeId: ""
            property string shownTake: "t1"
            property string splatId: ""
            property string shownSplat: "s1"
            property var day: null
            property int batch: 0

            function change(work) { work() }
        }
    }

    function pane(file) {
        const start = createTemporaryObject(starter, this)
        const comp = Qt.createComponent("../qml/vfx/" + file)
        compare(comp.status, Component.Ready, comp.errorString())
        tryVerify(() => stage.visible, 2000)
        const made = createTemporaryObject(comp, stage.contentItem, { start: start, width: 420, height: 800 })
        verify(made, "pane")
        made.active = true
        tryVerify(() => made.view !== null, 2000)

        return made
    }

    function test_a_take_shows_its_media_and_may_record() {
        Vfx.takeViewJson = JSON.stringify({
            id: "t1", day_id: "day-1", slate: { picture: "12", setup: "3", take: 1, label: "12/3 T1" },
            time: "2026-12-03T10:00:00+01:00", previous: null, setup_id: "s1", fields: [],
            setup_fields: [], shot: null, splat: null, incomplete: false, changed_count: 0,
            media: [photo, voice], warnings: []
        })

        const take = pane("TakePane.qml")

        compare(named(take, "mediaChip", []).length, 2)
        compare(one(take, "voiceButton").visible, true)
        Vfx.takeViewJson = "null"
    }

    function test_a_splat_shows_its_photos_and_has_no_voice_note() {
        Vfx.splatViewJson = JSON.stringify({
            id: "s1", label: "S1", time: null, default_date: "", room: "", room_suggestions: [],
            light: "", fields: [], incomplete: false, changed_by: "", media: [photo], warnings: []
        })

        const splat = pane("SplatPane.qml")

        compare(named(splat, "mediaChip", []).length, 1)
        compare(one(splat, "voiceButton").visible, false)
        Vfx.splatViewJson = "null"
    }

    function test_a_refused_camera_is_said_on_the_camera_page() {
        const comp = Qt.createComponent("../qml/Main.qml")
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        const host = win.pageStack.currentItem
        const strip = createTemporaryObject(Qt.createComponent("../qml/vfx/MediaStrip.qml"), host, { owner: "t1", width: 420 })
        Capture.error = "ui.error.camera_denied"

        one(strip, "photoButton").clicked()
        tryCompare(win.pageStack, "depth", 2, 2000)

        compare(one(win.pageStack.currentItem, "cameraNote").text, "ui.error.camera_denied")
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
    }
}
