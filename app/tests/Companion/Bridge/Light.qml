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
    property int looks: 0
    property var lookValue: ({
        frame_on: true, frame_ratio: 2.39, lut_on: false, legend: true, false_template: "wall",
        wave_opacity: 1.0, wave_mode: "luma", scope_gain: false, scope_bright: false,
        scope_skin: true, scope_targets: true, mono: "luma", top_view: "false_color",
        bottom_view: "wave", focus: ""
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
    function setDistance(metres) { return light.run("distance:" + metres) }
    function toggleCheck(check) { return light.run("check:" + check) }
    function nextSetup() { return light.run("next") }
    function rename(id, name) { return light.run("rename:" + id + ":" + name) }
    function remove(id) { return light.run("remove:" + id) }
    function look() { return JSON.stringify(light.lookValue) }
    function setLook(json) { light.lookValue = JSON.parse(json); ++light.looks; return true }
    function frameRatio(w, h) {
        const r = Number(String(w).replace(",", ".")) / Number(String(h).replace(",", "."))
        return r >= 0.2 && r <= 10 ? r : 0
    }
    function homeView() { return light.homeJson }
    function measurementView(id) { return light.measurements[id] ?? "" }
}
