pragma Singleton
import QtQuick

// Test double of the bridge's `Light` (QML tests): views are JSON strings the tests set, commands
// are noted in `calls` and succeed unless `failKey` is set.
QtObject {
    id: light

    property string error: ""
    property string detail: ""
    signal failed(string key)
    signal changed()
    signal removed(string projectId, string kind, string key, string kindText)

    property string homeJson: JSON.stringify({ distance: "", distance_note: "", card: "", checks: [], done: 0, items: [] })
    property string measureJson: "null"
    property string responseJson: JSON.stringify({ usable: true, note: "" })
    property var measurements: ({})
    property string failKey: ""
    property var calls: []
    function share(id) { light.calls = light.calls.concat(["share:" + id]); return JSON.stringify("/out/" + id + ".jpg") }
    property int looks: 0
    property var lookValue: ({
        greenscreen: false, frame_on: true, frame_ratio: 2.39, legend: true, wave_opacity: 1.0, view: "false_color",
        fill: false
    })

    function run(call) {
        light.calls = light.calls.concat([call])
        if (light.failKey !== "") {
            light.failed(light.failKey)
            return false
        }
        light.changed()
        return true
    }

    function response(full, half) { return light.responseJson }
    function measure(frame) { return light.measureJson }
    function takeCard(frame) { return light.run("card:" + frame) }
    function keep(file) { return light.run("keep:" + file) ? "m1" : "" }
    function foot() { return JSON.stringify({ title: light.lookValue.greenscreen ? "84 %" : "Falschfarbe", sub: "ARRI", more: "", place: "Wartburg", when: "3.12.2026 · 21:30" }) }
    function keepPicture(file) { return light.run("picture:" + file) ? "p1" : "" }
    function pictureView(id) { return light.measurements[id] ?? "" }
    function setDistance(metres) { return light.run("distance:" + metres) }
    function toggleCheck(check) { return light.run("check:" + check) }
    function toggleKeptCheck(check) { return light.run("keptCheck:" + check) }
    // The project's list, as `checks` has it.
    readonly property var standardChecks: [{ id: "folds", name: "Stoff ohne Falten", done: false }, { id: "floor", name: "Boden hell", done: false }]
    property var ownChecks: null
    function checks() { return JSON.stringify({ checks: light.ownChecks ?? light.standardChecks, own: light.ownChecks !== null }) }
    function keepChecks(call, list) {
        if (!light.run(call)) {
            return false
        }
        light.ownChecks = list
        return true
    }
    function addCheck(name) {
        const list = light.ownChecks ?? light.standardChecks
        return light.keepChecks("checkAdd:" + name, list.concat([{ id: "c" + list.length, name: name.trim(), done: false }]))
    }
    function renameCheck(id, name) {
        return light.keepChecks("checkName:" + id + ":" + name, (light.ownChecks ?? light.standardChecks).map(c => c.id === id ? Object.assign({}, c, { name: name }) : c))
    }
    function removeCheck(id) {
        return light.keepChecks("checkRemove:" + id, (light.ownChecks ?? light.standardChecks).filter(c => c.id !== id))
    }
    function resetChecks() { return light.keepChecks("checksReset", null) }
    function checksAsked() { return light.run("asked") }
    function nextSetup() { return light.run("next") }
    function rename(id, name) { return light.run("rename:" + id + ":" + name) }
    function remove(id) { return light.run("remove:" + id) }
    function look() { return JSON.stringify(light.lookValue) }
    function setLook(json) { light.lookValue = JSON.parse(json); ++light.looks; return true }
    // The LUTs (`luts`), the chain (`chain`, null for none) and the files loaded (`addLut`).
    property var lutsValue: []
    property var chainValue: null
    function luts() { return JSON.stringify(light.lutsValue) }
    function chain() { return JSON.stringify(light.chainValue) }
    function chainOf(id) { return JSON.stringify(light.chainValue) }
    function addLut(file, name) {
        light.calls = light.calls.concat(["addLut:" + file + ":" + name])
        return "lut-1"
    }
    function setLutInput(id, input) {
        light.calls = light.calls.concat(["setLutInput:" + id + ":" + input])
        return true
    }
    function removeLut(id) {
        light.calls = light.calls.concat(["removeLut:" + id])
        return true
    }
    // What `bands` answers: a maker's scale or [] for the wall's own.
    property var bandsValue: []
    function bands() { return JSON.stringify(light.bandsValue) }
    // The project's own templates by id, as `ownTemplate` has them, without the colours.
    property var ownTemplates: ({})
    function templates() {
        const makers = [["wall", "Wand in Blenden"], ["arri", "ARRI"], ["red", "RED"], ["blackmagic", "Blackmagic"], ["smallhd", "SmallHD"]]
        const own = Object.keys(light.ownTemplates).map(id => ({ value: id, text: light.ownTemplates[id].name, own: true }))
        const green = light.lookValue.greenscreen
        return JSON.stringify(makers.filter(m => green || m[0] !== "wall").map(m => ({ value: m[0], text: m[1], own: false })).concat(green ? [] : own))
    }
    function addTemplate() {
        const id = "t" + Object.keys(light.ownTemplates).length
        light.ownTemplates = Object.assign({}, light.ownTemplates, { [id]: { name: "Vorlage 1", bands: [
            { from: "0", to: "2,5", low: 0, high: 0.025, color: "purple" }, { from: "38", to: "42", low: 0.38, high: 0.42, color: "green" }] } })
        light.lookValue = Object.assign({}, light.lookValue, { false_own: id })
        light.changed()
        return id
    }
    function ownTemplate(id) {
        const colors = [{ color: "purple", text: "Violett" }, { color: "green", text: "Grün" }, { color: "red", text: "Rot" }]
        return light.ownTemplates[id] ? JSON.stringify(Object.assign({ colors: colors, room: true }, light.ownTemplates[id])) : ""
    }
    function setTemplate(id, json) {
        const text = JSON.parse(json)
        const share = n => Number(n.replace(",", ".")) / 100
        const bands = text.bands.map(b => Object.assign({ low: share(b.from), high: share(b.to) }, b)).sort((a, b) => a.low - b.low)
        // As the session: none empty, none over another.
        if (bands.some((b, i) => !(b.low < b.high) || i > 0 && bands[i - 1].high > b.low)) {
            return false
        }
        light.ownTemplates = Object.assign({}, light.ownTemplates, { [id]: { name: text.name, bands: bands } })
        light.changed()
        return true
    }
    function addBand(id) {
        const bands = light.ownTemplates[id].bands.concat([{ from: "67,5", to: "72,5", low: 0.675, high: 0.725, color: "red" }])
        light.ownTemplates = Object.assign({}, light.ownTemplates, { [id]: { name: light.ownTemplates[id].name, bands: bands } })
        return true
    }
    function removeTemplate(id) {
        const left = Object.assign({}, light.ownTemplates)
        delete left[id]
        light.ownTemplates = left
        light.lookValue = Object.assign({}, light.lookValue, { false_own: null })
        light.changed()
        return true
    }
    // What `addFrame` answers, whatever was typed; the tests set it.
    property real ratioAnswer: 16 / 9
    property var ownFrames: []
    function frames() {
        const usual = [["2,39 : 1", 2.39], ["1,85 : 1", 1.85], ["16:9", 16 / 9], ["4:3", 4 / 3], ["9:16", 9 / 16]]
        return JSON.stringify(usual.map(f => ({ id: "", text: f[0], ratio: f[1] })).concat(light.ownFrames))
    }
    function addFrame(w, h) {
        if (light.ratioAnswer > 0) {
            light.ownFrames = light.ownFrames.concat([{ id: "f" + light.ownFrames.length, text: w + " : " + h, ratio: light.ratioAnswer }])
        }
        return light.ratioAnswer
    }
    function removeFrame(id) {
        light.ownFrames = light.ownFrames.filter(f => f.id !== id)
        return true
    }
    function homeView() { return light.homeJson }
    function measurementView(id) { return light.measurements[id] ?? "" }
}
