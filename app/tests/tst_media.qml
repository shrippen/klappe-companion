import QtQuick
import QtQuick.Controls as QQC2
import QtTest
import Kante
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

    // With an overlay, as the app's window: the toasts stand in it.
    QQC2.ApplicationWindow {
        id: stage

        width: 420
        height: 800
        visible: true
    }

    function init() {
        Capture.canCapture = true
        Capture.recording = false
        Capture.starting = false
        Capture.error = ""
        Capture.calls = []
        Platform.opened = []
        Platform.openable = true
        Vfx.mediaCalled = []
        Vfx.photoGiven = []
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

    // The recheck of QA round 4: after a photo nothing in sight said that it hangs on the take.
    function test_a_kept_photo_is_told_above_the_buttons() {
        const bar = createTemporaryQmlObject("import QtQuick; Item { y: 600; width: 420; height: 60 }", stage.contentItem)
        const strip = make({ above: bar })

        Vfx.photoKept("t2", "other.jpg", "m1")
        verify(!strip.kept.shown, "another take's")
        Vfx.photoKept("t1", "lost.jpg", "")
        verify(!strip.kept.shown, "it was not kept")
        Vfx.photoKept("t1", "mine.jpg", "m2")

        verify(strip.kept.shown)
        compare(strip.kept.text, "ui.media.kept")
        verify(strip.kept.mapToItem(stage.contentItem, 0, strip.kept.height).y <= 600)
    }

    // A photo right after a delete: its message leaves "undo" free.
    function test_a_kept_photo_leaves_undo_free() {
        const strip = make({ media: [photo] })
        strip.remove(photo)
        verify(strip.undo.shown)

        Vfx.photoKept("t1", "mine.jpg", "m2")

        verify(strip.kept.mapToItem(stage.contentItem, 0, strip.kept.height).y
            <= strip.undo.mapToItem(stage.contentItem, 0, 0).y)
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

        // In sight wherever the list is scrolled to (review of #220).
        compare(strip.unopened.shown, true)
        compare(strip.unopened.text, "ui.media.open_failed")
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

    // What Main.qml makes once: it keeps what Capture brings.
    function keeper() {
        const comp = Qt.createComponent("../qml/vfx/MediaKeeper.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const made = createTemporaryObject(comp, this)
        verify(made, "keeper")

        return made
    }

    function test_a_voice_note_is_recorded_and_attached() {
        keeper()
        const strip = make({ voice: true })

        one(strip, "voiceButton").clicked()
        compare(Capture.calls, ["closeCamera", "startVoice:vfx:t1"])
        compare(one(strip, "recordingTime").visible, true)
        compare(one(strip, "photoButton").visible, false)

        one(strip, "stopButton").clicked()
        Capture.voiceTaken("voice-1.m4a", "vfx:t1")

        compare(Vfx.mediaCalled, ["attach", "t1", "voice", "voice-1.m4a"])
        compare(one(strip, "recordingTime").visible, false)
    }

    // Leaving the day destroyed the page; nobody stopped the recording and nobody took its file.
    function test_a_note_running_when_the_page_goes_is_stopped_and_kept() {
        keeper()
        const strip = make({ voice: true })
        one(strip, "voiceButton").clicked()

        strip.destroy()
        tryVerify(() => Capture.calls.indexOf("stopVoice") >= 0, 2000)
        Capture.voiceTaken("voice-1.m4a", "vfx:t1")

        compare(Vfx.mediaCalled, ["attach", "t1", "voice", "voice-1.m4a"])
    }

    // Leaving the day pops the page, which stays made but hidden: nothing is destroyed.
    function test_a_note_running_when_the_page_is_hidden_is_stopped() {
        keeper()
        const strip = make({ voice: true })
        one(strip, "voiceButton").clicked()

        strip.visible = false

        compare(Capture.calls.indexOf("stopVoice") >= 0, true)
        Capture.voiceTaken("voice-1.m4a", "vfx:t1")
        compare(Vfx.mediaCalled, ["attach", "t1", "voice", "voice-1.m4a"])
    }

    function test_a_note_running_when_its_page_is_popped_is_stopped() {
        const win = mainWindow()
        const host = win.pageStack.currentItem
        const strip = createTemporaryObject(Qt.createComponent("../qml/vfx/MediaStrip.qml"), host, { owner: "t1", voice: true, width: 420 })
        one(strip, "voiceButton").clicked()
        compare(Capture.recording, true)

        win.pageStack.pop()

        tryVerify(() => Capture.calls.indexOf("stopVoice") >= 0, 2000)
        settle(win)
    }

    function test_a_note_goes_to_the_take_it_began_on_when_another_is_shown() {
        keeper()
        const strip = make({ voice: true })
        one(strip, "voiceButton").clicked()

        strip.owner = "t2"
        compare(Capture.calls.indexOf("stopVoice") >= 0, true)
        Capture.voiceTaken("voice-1.m4a", "vfx:t1")

        compare(Vfx.mediaCalled, ["attach", "t1", "voice", "voice-1.m4a"])
    }

    // Another day showed the running recording as its own, with an empty owner.
    function test_another_take_shows_no_controls_of_a_recording_that_is_not_its_own() {
        const mine = make({ voice: true, owner: "t1" })
        const other = make({ voice: true, owner: "t9" })
        one(mine, "voiceButton").clicked()

        compare(one(mine, "recordingTime").visible, true)
        compare(one(other, "recordingTime").visible, false)
        compare(one(other, "stopButton").visible, false)
        compare(one(other, "voiceButton").visible, false)
    }

    function test_a_refused_microphone_is_said() {
        const strip = make({ voice: true })

        one(strip, "voiceButton").clicked()
        Capture.failed("ui.error.mic_denied")

        compare(one(strip, "mediaNote").text, "ui.error.mic_denied")
    }

    function mainWindow() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)

        return win
    }

    function openCamera(win) {
        const host = win.pageStack.currentItem
        const strip = createTemporaryObject(Qt.createComponent("../qml/vfx/MediaStrip.qml"), host, { owner: "t1", width: 420 })
        verify(strip, "strip")

        one(strip, "photoButton").clicked()
        tryVerify(() => win.pageLayer.page !== null, 2000, "the camera page")
        compare(win.pageLayer.page.objectName, "cameraPage")
    }

    // PageCache has finished its async preload; torn down earlier it calls into a dead window.
    function settle(win) {
        tryVerify(() => win.pages.settled, 15000)
    }

    function test_a_photo_goes_through_the_camera_page() {
        const win = mainWindow()
        openCamera(win)
        const page0 = win.pageLayer.page
        compare(Capture.calls.indexOf("openCamera:vfx:t1") >= 0, true)

        page0.request = Capture.takePhoto()
        Capture.photoTaken("photo-1.jpg", "{\"make\":\"Google\"}", "vfx:t1", page0.request)

        compare(Vfx.photoGiven, ["t1", "photo-1.jpg", "{\"make\":\"Google\"}"])
        // The photo is made ready on a thread: the page waits for its answer, then closes.
        win.pageLayer.page.busy = true
        verify(win.pageLayer.page !== null, "still open")
        Vfx.finishPhoto()
        tryCompare(win.pageLayer, "page", null, 3000)
        tryVerify(() => Capture.calls.indexOf("closeCamera") >= 0, 2000)
        settle(win)
    }

    // The app makes the keeper itself (Main.qml): nothing else listens when the page is gone.
    function test_the_app_keeps_a_note_that_ends_with_no_page() {
        const win = mainWindow()

        Capture.voiceTaken("voice-1.m4a", "vfx:t7")

        tryCompare(Vfx, "mediaCalled", ["attach", "t7", "voice", "voice-1.m4a"], 2000)
        settle(win)
    }

    function test_the_keeper_ignores_what_another_module_asked_for() {
        const win = mainWindow()

        Capture.voiceTaken("voice-1.m4a", "other:t7")
        Capture.photoTaken("photo-1.jpg", "{}", "other:t7", 1)
        wait(200)

        compare(Vfx.mediaCalled, [])
        compare(Vfx.photoGiven, [])
        settle(win)
    }

    // The first photo is still on its way when the second page asks: it must not close this one.
    function test_the_camera_page_closes_only_for_its_own_photo() {
        const win = mainWindow()
        openCamera(win)
        const page = win.pageLayer.page
        page.request = Capture.takePhoto()
        page.busy = true
        Capture.photoTaken("mine.jpg", "{}", "vfx:t1", page.request)

        Vfx.photoKept("t1", "earlier.jpg", "media-0")
        verify(win.pageLayer.page !== null, "still open")
        compare(page.busy, true)
        Vfx.photoKept("t1", "mine.jpg", "media-1")

        tryCompare(win.pageLayer, "page", null, 3000)
        settle(win)
    }

    // Back right after the shutter and "Foto" at another take: were the first photo lost on its way,
    // the second would be taken for it and kept at the wrong take.
    function test_the_shutter_waits_for_the_photo_before() {
        const win = mainWindow()
        Capture.photoWaiting = true
        openCamera(win)
        const shutter = one(win.pageLayer.page, "shutter")
        compare(shutter.enabled, false)

        Capture.photoWaiting = false
        compare(shutter.enabled, true)
        settle(win)
    }

    // The page, with its preview, is kept for the whole run (PageCache).
    function test_the_camera_page_and_its_preview_stay() {
        const win = mainWindow()
        settle(win)
        openCamera(win)
        const first = win.pageLayer.page
        let destroyed = false
        first.Component.destruction.connect(() => destroyed = true)

        Capture.calls = []
        win.pageLayer.close()
        tryCompare(win.pageLayer, "page", null, 2000)
        tryVerify(() => Capture.calls.includes("closeCamera"), 2000, "the camera is freed")
        wait(800)

        verify(!destroyed, "the preview is kept")
        openCamera(win)
        compare(win.pageLayer.page, first)
    }

    // Closing the camera takes 0.7 s on the Pixel 4: done while the page was still to be seen, it
    // stood there empty with "Kamera startet" after every photo.
    function test_the_camera_stops_once_the_page_is_out_of_sight() {
        const win = mainWindow()
        settle(win)
        openCamera(win)
        Capture.calls = []

        win.pageLayer.close()
        wait(300)
        compare(Capture.calls, [], "the page may still be seen")

        tryCompare(Capture, "calls", ["closeCamera"], 2000)
    }

    // Reading the day again takes up to a second on the Pixel 4: the shutter must not offer a
    // second photo while the page is about to go.
    function test_the_shutter_stays_off_until_the_page_goes() {
        const win = mainWindow()
        openCamera(win)
        const page = win.pageLayer.page
        page.request = Capture.takePhoto()
        page.busy = true
        Capture.photoTaken("mine.jpg", "{}", "vfx:t1", page.request)
        let offered = false
        page.busyChanged.connect(() => offered = offered || !page.busy)

        Vfx.photoKept("t1", "mine.jpg", "media-1")

        tryCompare(win.pageLayer, "page", null, 3000)
        wait(800)
        verify(!offered)
        openCamera(win)
        compare(page.busy, false, "ready for the next one")
        settle(win)
    }

    // Review of #157: camera and microphone share one session in Qt. A note begun while the camera
    // still ran ended with it, unnoticed.
    function test_a_note_right_after_the_photo_waits_for_no_camera() {
        const win = mainWindow()
        settle(win)
        openCamera(win)
        const strip = createTemporaryObject(Qt.createComponent("../qml/vfx/MediaStrip.qml"), win.pageStack.currentItem, { owner: "t1", width: 420, voice: true })
        Capture.calls = []
        win.pageLayer.close()

        strip.startVoice()

        compare(Capture.calls, ["closeCamera", "startVoice:vfx:t1"])
        settle(win)
    }

    // Review of #157: a note waiting for the camera to close began after the next photo, long
    // after it was asked for.
    function test_the_next_photo_drops_a_waiting_note() {
        const win = mainWindow()
        settle(win)
        const strip = createTemporaryObject(Qt.createComponent("../qml/vfx/MediaStrip.qml"), win.pageStack.currentItem, { owner: "t1", width: 420, voice: true })
        Capture.starting = true
        strip.startVoice()
        Capture.calls = []

        strip.takePhoto()

        compare(Capture.calls, ["stopVoice", "openCamera:vfx:t1"])
        Capture.starting = false
        settle(win)
    }

    // Review of #157: a photo that never came (the phone locked right after the shutter) is told
    // whatever page shows by now, and by name: "the camera reports an error" said nothing of it.
    function test_a_lost_photo_is_told_on_every_page() {
        const win = mainWindow()
        settle(win)
        openCamera(win)
        const page = win.pageLayer.page
        page.request = Capture.takePhoto()
        page.busy = true
        win.pageLayer.close()
        tryCompare(win.pageLayer, "page", null, 2000)

        Capture.photoLost("vfx:t1")

        compare(win.failKey, "ui.error.photo_lost")
        win.failKey = ""
        settle(win)
    }

    function test_after_a_lost_photo_the_shutter_is_back() {
        const win = mainWindow()
        settle(win)
        openCamera(win)
        const page = win.pageLayer.page
        page.busy = true

        Capture.photoLost("vfx:t1")

        compare(page.busy, false)
        settle(win)
    }

    // Review of #158: the bar asked for the photo once more and covered the shutter.
    function test_the_failure_bar_leaves_the_shutter_free() {
        const win = mainWindow()
        settle(win)
        openCamera(win)
        const shutter = findChild(win.pageLayer.page, "shutter")

        Capture.photoLost("vfx:t1")
        tryVerify(() => win.footer.height > 0, 2000)
        wait(100)

        verify(shutter.mapToItem(null, 0, shutter.height).y <= win.height - win.footer.height)
        settle(win)
    }

    // The note waited for that photo and begins now: leaving must still stop it.
    function test_a_lost_photo_leaves_the_waiting_note() {
        const strip = make({ voice: true })
        Capture.starting = true
        strip.startVoice()

        Capture.photoLost("vfx:t1")

        verify(strip.voiceAsked)
        compare(strip.note, "")
        Capture.starting = false
    }

    // Android's back hid the page at once and the one below came 1.3 s later (Pixel 4, the camera
    // was closing): an empty screen. The day stays shown below the camera now.
    function test_the_systems_back_closes_only_the_camera() {
        const win = mainWindow()
        settle(win)
        win.pages.open("vfx/StartPage", { projectId: "p1", dayId: "d1" })
        wait(800)
        const day = win.pageStack.currentItem
        win.pages.open("vfx/CameraPage", { owner: "t1", ownerName: "" })
        tryVerify(() => win.pageLayer.opened, 2000)
        verify(day.visible, "the day is ready below")

        win.requestActivate()
        tryVerify(() => win.active, 2000)
        // Qt takes Android's back for a popup as Escape is taken here.
        keyClick(Qt.Key_Escape)

        tryCompare(win.pageLayer, "page", null, 2000)
        compare(win.pageStack.currentItem, day)
        compare(win.pageStack.depth, 2)
        wait(800)
    }

    // To the start page while the camera is open (a replaced backup, another module): it goes too.
    function test_the_camera_goes_with_the_pages_below() {
        const win = mainWindow()
        settle(win)
        openCamera(win)

        win.resetData()

        compare(win.pageLayer.page, null)
        openCamera(win)
        win.showPage("shell/AboutPage", {})
        compare(win.pageLayer.page, null, "a page opened meanwhile is not hidden")
        wait(800)
    }

    // Review of #157: two clicks before the page came made a second camera page, thrown away after.
    function test_two_clicks_open_one_camera_page() {
        const win = mainWindow()
        settle(win)
        openCamera(win)
        const page = win.pageLayer.page

        win.pages.open("vfx/CameraPage", { owner: "t1", ownerName: "" })

        verify(win.pageLayer.page !== null, "still open")
        compare(win.pageLayer.page, page)
    }

    // Back and open again at once: the camera opened for the second time is not stopped.
    function test_a_camera_opened_again_at_once_stays_open() {
        const win = mainWindow()
        settle(win)
        openCamera(win)
        win.pageLayer.close()
        tryCompare(win.pageLayer, "page", null, 2000)
        Capture.calls = []

        openCamera(win)
        wait(1000)

        verify(!Capture.calls.includes("closeCamera"))
    }

    // The kept preview holds the last picture of the photo before (seen on the Pixel 4): it shows
    // only while the camera runs.
    function test_no_old_picture_while_the_camera_starts() {
        const win = mainWindow()
        Capture.cameraReady = false
        openCamera(win)
        const preview = one(win.pageLayer.page, "cameraPreview")

        compare(preview.visible, false)
        Capture.cameraReady = true
        compare(preview.visible, true)
        settle(win)
    }

    // A sync that changes data while the photo is made ready: the page still closes for its photo.
    function test_a_change_of_data_does_not_forget_the_photo() {
        const win = mainWindow()
        openCamera(win)
        const page = win.pageLayer.page
        page.request = Capture.takePhoto()
        page.busy = true
        Capture.photoTaken("mine.jpg", "{}", "vfx:t1", page.request)

        page.refresh()
        compare(page.busy, true)
        Vfx.photoKept("t1", "mine.jpg", "media-1")

        tryCompare(win.pageLayer, "page", null, 3000)
        settle(win)
    }

    // Left while a photo was being made ready: the next opening must not wait for it.
    function test_the_camera_page_opens_ready_for_the_next_photo() {
        const win = mainWindow()
        settle(win)
        openCamera(win)
        const first = win.pageLayer.page
        first.busy = true
        first.request = 1
        first.file = "earlier.jpg"
        win.pageLayer.close()
        tryCompare(win.pageLayer, "page", null, 2000)

        openCamera(win)

        const page = win.pageLayer.page
        compare(page.busy, false)
        compare(page.file, "")
        Vfx.photoKept("t1", "earlier.jpg", "media-0")
        compare(win.pageLayer.page, page, "still open")
    }

    // Leaving while the microphone permission is still asked: nothing may start afterwards.
    function test_a_note_still_waiting_for_the_permission_is_cancelled_when_the_page_goes() {
        const strip = make({ voice: true })
        Capture.starting = true
        one(strip, "voiceButton").clicked()

        strip.visible = false

        compare(Capture.calls, ["closeCamera", "startVoice:vfx:t1", "stopVoice"])
    }

    function test_the_camera_page_says_it_is_saving_while_the_photo_is_made_ready() {
        const win = mainWindow()
        openCamera(win)
        const page = win.pageLayer.page

        page.busy = true

        compare(one(page, "cameraNote").text, "ui.capture.saving")
        compare(one(page, "cameraNote").visible, true)
        settle(win)
    }

    function test_a_photo_that_cannot_be_made_ready_keeps_the_page_and_ends_busy() {
        const win = mainWindow()
        openCamera(win)
        const page = win.pageLayer.page
        Vfx.photoOk = false
        page.request = Capture.takePhoto()
        Capture.photoTaken("photo-1.jpg", "{}", "vfx:t1", page.request)
        page.busy = true

        Vfx.finishPhoto()

        compare(page.busy, false)
        verify(win.pageLayer.page !== null, "still open")
        settle(win)
    }

    // Back right after the shutter: the page is gone, the photo still arrives.
    function test_a_photo_taken_after_back_is_kept() {
        const win = mainWindow()
        openCamera(win)
        win.pageLayer.close()
        tryCompare(win.pageLayer, "page", null, 2000)

        Capture.photoTaken("photo-1.jpg", "{}", "vfx:t1", 1)

        compare(Vfx.photoGiven, ["t1", "photo-1.jpg", "{}"])
        settle(win)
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
        const win = mainWindow()
        const host = win.pageStack.currentItem
        const strip = createTemporaryObject(Qt.createComponent("../qml/vfx/MediaStrip.qml"), host, { owner: "t1", width: 420 })
        Capture.error = "ui.error.camera_denied"

        one(strip, "photoButton").clicked()
        tryVerify(() => win.pageLayer.page !== null, 2000)

        compare(one(win.pageLayer.page, "cameraNote").text, "ui.error.camera_denied")
        tryVerify(() => win.pages.settled, 15000)
    }

    // QA Q4-13: going back from the question about the microphone is no error.
    function test_a_refused_microphone_is_no_red_error() {
        const strip = make({ voice: true })
        one(strip, "voiceButton").clicked()

        Capture.failed("ui.error.mic_denied")

        const note = one(strip, "mediaNote")
        compare(note.text, "ui.error.mic_denied")
        verify(Qt.colorEqual(note.color, KanteStyle.mutedTextColor), note.color)
    }

    // Under a long list of media the note lay out of sight of the button that was tapped.
    function test_a_note_stands_between_the_buttons_and_the_media() {
        const strip = make({ voice: true, media: [tc.photo, tc.voice] })
        one(strip, "voiceButton").clicked()

        Capture.failed("ui.error.mic_denied")

        const note = one(strip, "mediaNote")
        const chip = named(strip, "mediaChip", [])[0]
        tryVerify(() => note.height > 0 && topOf(strip, note) >= bottomOf(strip, one(strip, "voiceButton")))
        verify(bottomOf(strip, note) <= topOf(strip, chip), bottomOf(strip, note) + " > " + topOf(strip, chip))
    }

    function topOf(strip, item) {
        return item.mapToItem(strip, 0, 0).y
    }

    function bottomOf(strip, item) {
        return item.mapToItem(strip, 0, item.height).y
    }
}
