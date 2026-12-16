pragma Singleton
import QtQuick

// Test double of the bridge's `Sucher` (QML tests): neutral values, the calls are counted.
QtObject {
    id: sucher

    property string error: ""
    property string detail: ""
    signal failed(string key)
    signal changed()
    signal removed(string projectId, string kind, string key, string kindText)

    property bool project: true
    property var placesValue: [{ id: "a-hof", name: "Burghof" }]
    // By location id, "" for none.
    property var stillsValue: ({})
    property var formatValue: ({ name: "Super 35", width_mm: 24.89, height_mm: 18.66 })
    property var formatsValue: [sucher.formatValue, { name: "Full frame", width_mm: 36, height_mm: 24 }]
    property var fieldsValue: [{ key: "format", name: "Kameraformat", shown: true }, { key: "place", name: "Drehort", shown: false }]
    property var lastPlaceValue: null
    property var lookValue: ({ frame_on: true, frame_ratio: 2.39, lut: null, lut_on: false, fill: false })
    property var lensesValue: ({ kind: "set", set: [18, 25, 35, 50, 85, 135], zoom_min: 18, zoom_max: 135 })
    property real scaleValue: 1
    property var calls: []

    function run(call) {
        sucher.calls = sucher.calls.concat([call])
        return true
    }
    function hasProject() { return sucher.project }
    function places() { return JSON.stringify(sucher.placesValue) }
    function look() { return JSON.stringify(sucher.lookValue) }
    function setLook(json) { sucher.lookValue = JSON.parse(json); return true }
    function lenses() { return JSON.stringify(sucher.lensesValue) }
    function setLenses(json) {
        const next = JSON.parse(json)
        next.set.sort((a, b) => a - b)
        sucher.lensesValue = next
        return true
    }
    function focal(text) { return Number(text.replace(",", ".")) || 0 }
    function scale() { return sucher.scaleValue }
    function setScale(scale) { sucher.scaleValue = scale; return true }
    function lastPlace() { return JSON.stringify(sucher.lastPlaceValue) }
    function stills(place) { return JSON.stringify(sucher.stillsValue[place] ?? []) }
    function gallery() {
        return JSON.stringify([{ id: "", name: "ui.sucher.no_place" }].concat(sucher.placesValue).map(p => {
            const stills = sucher.stillsValue[p.id] ?? []
            return { id: p.id, name: p.name, count: stills.length, newest: stills.slice(0, 6) }
        }))
    }
    // The file cannot be made, as when the picture is not on this device.
    property bool shareFails: false
    function share(id) { sucher.run("share:" + id); return JSON.stringify(sucher.shareFails ? "" : "/out/" + id + ".jpg") }
    function sharePlace(place) { sucher.run("sharePlace:" + place); return JSON.stringify("/out/" + place + ".zip") }
    function format() { return JSON.stringify(sucher.formatValue) }
    function formats() { return JSON.stringify(sucher.formatsValue) }
    function setFormat(name, w, h) { return sucher.run("format:" + name) }
    function foot(focal, fw, fh, lut, place, lat, lon) { return JSON.stringify({ title: focal + " mm", sub: "Super 35", more: "2,39 : 1", place: place, when: "3.12.2026 · 21:30" }) }
    function footFields() { return JSON.stringify(sucher.fieldsValue) }
    function setFootFields(json) {
        const next = JSON.parse(json)
        sucher.fieldsValue = sucher.fieldsValue.map(f => Object.assign({}, f, { shown: next.includes(f.key) }))
        return sucher.run("fields:" + json)
    }
    // Where the last still was taken, [lat, lon].
    property var keptAt: []
    function keep(file, focal, fw, fh, lut, place, lat, lon) {
        sucher.keptAt = [lat, lon]
        return sucher.run("keep:" + file + ":" + place) ? "s1" : ""
    }
    function setPlace(id, place) { return sucher.run("place:" + id + ":" + place) }
    function setName(id, text) { return sucher.run("name:" + id + ":" + text) }
    function setNote(id, text) { return sucher.run("note:" + id + ":" + text) }
    // As the bridge: the still is gone and the pages reread before the call is back.
    function remove(id) {
        sucher.run("remove:" + id)
        const left = {}
        for (const place in sucher.stillsValue) {
            left[place] = sucher.stillsValue[place].filter(s => s.id !== id)
        }
        sucher.stillsValue = left
        Shell.bump()
        return true
    }
}
