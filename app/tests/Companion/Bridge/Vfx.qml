pragma Singleton
import QtQuick

// Test double of the bridge's `Vfx` (QML tests, app/tests): the members the pages read, with
// neutral values. Views are JSON strings as in the real bridge; commands do nothing and fail.
// The rest is in `Shell.qml`.
QtObject {
    id: vfx

    property string error: ""
    property string detail: ""
    signal failed(string key)
    signal changed()
    signal removed(string projectId, string kind, string key, string kindText)

    // The last join of days: [project, first, second]; the double joins.
    property var joined: []
    function joinDays(project, first, second) {
        vfx.joined = [project, first, second]
        return true
    }

    // A day without takes: the take view of StartPage has its head, empty state and tabs.
    property string dayListJson: "[]"
    property string dayViewJson: "null"
    // The field page: no field.
    property string fieldViewJson: "null"

    function dayList() { return dayListJson }
    // A view for a day id (JSON); a day without one gets `dayViewJson`.
    property var dayViewsById: ({})
    function newSetupView(take) { return "null" }
    function dayView(id) { return dayViewsById[id] ?? dayViewJson }
    // The lens and filter lists (JSON); a test sets them.
    property string lensListJson: "[]"
    property string filterListJson: "[]"
    function lensList() { return lensListJson }
    // The name and details (JSON) of the last lens made, and the id the double gives it.
    property string lensMade: ""
    property string lensDetails: ""
    function addLens(name, details) {
        vfx.lensMade = name
        vfx.lensDetails = details
        return "lens-new"
    }
    // The edits made to a lens, as [id, json] pairs.
    property var lensEdits: []
    function editLens(id, editJson) {
        vfx.lensEdits = vfx.lensEdits.concat([[id, editJson]])
        return true
    }
    function filterList() { return filterListJson }
    // The name of the last filter added, and the id the double gives it.
    property string filterAdded: ""
    function addFilter(name) {
        vfx.filterAdded = name
        return "filter-new"
    }
    // The take view of TakePane; `takeViewJson` for any take.
    property string takeViewJson: "null"
    function takeView(id) { return takeViewJson }
    // The splat view of SplatPane, and the field rows of DayPage.
    property string splatViewJson: "null"
    function splatView(id) { return splatViewJson }
    property string dayFieldsJson: "[]"
    function dayFields(id) { return dayFieldsJson }
    property string openViewJson: "null"
    function openView(day) { return vfx.openViewJson }
    // The day's export and close (LF-76): the answers, "" for a failure, and what was asked.
    property string exportJson: JSON.stringify({ path: "/out/P_DT01.zip", gaps: [] })
    property int exported: 0
    function exportDay(day) {
        vfx.exported++
        return vfx.exportJson
    }
    property string closeJson: JSON.stringify({ state: "closed", text: "Tag abgeschlossen 21:40" })
    property var closedDays: []
    // As the real bridge: refused without ZIP or backup; else the day shows the mark afterwards, and the pages reread (`changed`).
    function closeDay(day, zip, backup) {
        if (zip === "" || backup === "") {
            vfx.error = "ui.error.not_closed"
            return ""
        }
        vfx.closedDays = vfx.closedDays.concat([day])
        const view = JSON.parse(vfx.dayViewJson)
        if (view !== null && vfx.closeJson !== "") {
            view.close = JSON.parse(vfx.closeJson)
            vfx.dayViewJson = JSON.stringify(view)
        }
        if (vfx.closeJson !== "") {
            vfx.changed()
        }
        return vfx.closeJson
    }
    // The ZIP was handed on: the day shows it, and the pages reread.
    property var sharedDays: []
    property string sharedJson: JSON.stringify({ state: "closed", text: "Tag abgeschlossen 21:40" })
    function dayShared(day) {
        vfx.sharedDays = vfx.sharedDays.concat([day])
        const view = JSON.parse(vfx.dayViewJson)
        if (view !== null) {
            view.close = JSON.parse(vfx.sharedJson)
            vfx.dayViewJson = JSON.stringify(view)
        }
        vfx.changed()
        return vfx.sharedJson
    }
    // The VFX shots of the day (LF-77): `{ note, shots }`.
    property string dayShotsJson: "{\"note\":null,\"shots\":[]}"
    function dayShots(day) { return dayShotsJson }
    // The settings of SettingsPage; the first day's names set, and whether the session takes them.
    property string settingsViewJson: "null"
    function settingsView() { return settingsViewJson }
    property var firstDaySet: []
    property bool firstDayTaken: true
    function setFirstDay(name) {
        firstDaySet = firstDaySet.concat([name])
        return firstDayTaken
    }
    property string templateViewJson: "null"
    function templateView(level) { return vfx.templateViewJson }
    function fieldView(id) { return fieldViewJson }
    // The shot row of a setup (LF-73): the row given, `null` for none (no Klappe link); the
    // shot the page set last, with the take it was for.
    property string shotRowJson: "null"
    property string shotSet: ""
    property string shotSetFor: ""
    // The answers the last new take was made with, as the page sent them.
    property var madeWith: null
    // The rows of the first-take sheet, and for each field id the row the session gives with a
    // value not yet saved (`setupRow`); "null" for none.
    property var setupFields: []
    property var setupRows: ({})
    function firstSetupView(day) {
        return JSON.stringify({ take_id: null, picture: "", proposed: "1", fields: vfx.setupFields, lens: null })
    }
    function setupRow(day, field, json) {
        return field in vfx.setupRows ? JSON.stringify(vfx.setupRows[field]) : "null"
    }
    function setupProposal(day, picture) { return JSON.stringify("1") }
    function dayProposal() { return JSON.stringify("DT06") }
    function newSetup(takeId, picture, setup, answers) {
        vfx.madeWith = JSON.parse(answers)
        return "t2"
    }
    function firstTake(day, picture, setup, answers) {
        vfx.madeWith = JSON.parse(answers)
        return "take-1"
    }
    // The slate the page set last: the take, its picture and setup, and its number.
    property var slateSet: null
    function setSlate(takeId, picture, setup, take) {
        vfx.slateSet = { id: takeId, picture: picture, setup: setup, take: take }
        return true
    }
    // The scan the page set last, with the take it was for (LF-17).
    property string splatSet: ""
    property string splatSetFor: ""
    // The last value saved, as [kind, id, field, json].
    property var roomSet: []
    function setSplatRoom(splatId, room) { vfx.roomSet = [splatId, room] }
    property var valueSet: []
    function setValue(kind, id, field, json) {
        vfx.valueSet = [kind, id, field, json]
        return true
    }
    // The last media call, as [call, args...]; attachMedia gives an empty id (failure).
    property var mediaCalled: []
    function attachMedia(ownerId, kind, file) {
        vfx.mediaCalled = ["attach", ownerId, kind, file]
        return "media-1"
    }
    // The last photo given to keepPhoto, [owner, file, meta]. As the real bridge, it answers with
    // `photoKept(owner, file, id)` once `finishPhoto()` says the thread is done; `photoOk` false fails it.
    signal photoKept(string ownerId, string file, string id)
    property var photoGiven: []
    property bool photoOk: true
    function keepPhoto(ownerId, file, meta) { vfx.photoGiven = [ownerId, file, meta] }
    function finishPhoto() {
        vfx.photoKept(vfx.photoGiven[0], vfx.photoGiven[1], vfx.photoOk ? "media-1" : "")
    }
    // What `remove` took, as "kind:id".
    property var removals: []
    function remove(kind, id) {
        vfx.removals = vfx.removals.concat([kind + ":" + id])
        return true
    }
    function removeMedia(id) {
        vfx.mediaCalled = ["remove", id]
        return true
    }
    function restoreMedia(id) {
        vfx.mediaCalled = ["restore", id]
        return true
    }
    // How many later takes lack the field (QA Q3-05), and the last fill asked for [take, field].
    property int followers: 0
    property var filled: []
    function gapFollowers(takeId, field) { return vfx.followers }
    property string filledTakes: "{\"takes\":[]}"
    property var takenBack: []
    function fillFollowers(takeId, field) {
        vfx.filled = [takeId, field]
        return vfx.filledTakes
    }
    function unfill(field, filled) {
        vfx.takenBack = [field, filled]
        return true
    }
    property string focal: "null"
    function focalIn(name) { return vfx.focal }
    function setTakeSplat(takeId, splatId) {
        vfx.splatSetFor = takeId
        vfx.splatSet = splatId
        return true
    }
    function shotRow(picture, setup, takeId) { return shotRowJson }
    function setShot(takeId, text) {
        vfx.shotSetFor = takeId
        vfx.shotSet = text
        return true
    }
}
