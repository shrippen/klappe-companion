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
    property var fieldsValue: ({ top: ["focal"], bottom: ["place"], all: [{ key: "focal", name: "Brennweite" }, { key: "place", name: "Drehort" }] })
    property var calls: []

    function run(call) {
        sucher.calls = sucher.calls.concat([call])
        return true
    }
    function hasProject() { return sucher.project }
    function places() { return JSON.stringify(sucher.placesValue) }
    function stills(place) { return JSON.stringify(sucher.stillsValue[place] ?? []) }
    function counts() {
        const all = {}
        for (const place in sucher.stillsValue) {
            all[place] = sucher.stillsValue[place].length
        }
        return JSON.stringify(all)
    }
    function format() { return JSON.stringify(sucher.formatValue) }
    function formats() { return JSON.stringify([sucher.formatValue, { name: "Full frame", width_mm: 36, height_mm: 24 }]) }
    function setFormat(name, w, h) { return sucher.run("format:" + name) }
    function bands(focal, fw, fh, lut, place, lat, lon) { return JSON.stringify({ top: focal + " mm", bottom: place }) }
    function bandFields() { return JSON.stringify(sucher.fieldsValue) }
    function setBandFields(json) {
        const next = JSON.parse(json)
        sucher.fieldsValue = Object.assign({}, sucher.fieldsValue, next)
        return sucher.run("fields:" + json)
    }
    function keep(file, focal, fw, fh, lut, place, lat, lon) { return sucher.run("keep:" + file + ":" + place) ? "s1" : "" }
    function setPlace(id, place) { return sucher.run("place:" + id + ":" + place) }
    function setName(id, text) { return sucher.run("name:" + id + ":" + text) }
    function setNote(id, text) { return sucher.run("note:" + id + ":" + text) }
    function remove(id) { return sucher.run("remove:" + id) }
    function restore(id) { return sucher.run("restore:" + id) }
}
