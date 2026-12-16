.pragma library

// The analysis views of the meter, in the order of the wheel (owner, 14.12.2026: five fixed views,
// kept in a list so they can be made free to choose later), `short` as the wheel names them.
var ALL = [
    { id: "false_color", key: "ui.light.view.color", short: "ui.light.short.false_color" },
    { id: "picture", key: "ui.light.view.picture", short: "ui.light.short.picture" },
    { id: "mono", key: "ui.light.view.mono", short: "ui.light.short.mono" },
    { id: "wave", key: "ui.light.view.wave", short: "ui.light.short.wave" },
    { id: "scope", key: "ui.light.view.scope", short: "ui.light.short.scope" }
]

// The choices of the views' menus: the look's key and its values, each with its text.
// "wall" only where a greenscreen is measured, which keeps its own choice of both.
var WAVE_MODES = ["wall", "luma", "red", "green", "blue", "parade"]

function templateKey(look) {
    return look.greenscreen ? "green_template" : "false_template"
}
// The template shown: the project's own, else the maker's.
function template(look) {
    return (look.greenscreen ? null : look.false_own) ?? look[templateKey(look)] ?? ""
}
// What the look says for a choice of `Light.templates`.
function templateValues(look, chosen) {
    return chosen.own ? { false_own: chosen.value }
                      : Object.assign({ [templateKey(look)]: chosen.value }, look.greenscreen ? {} : { false_own: null })
}
function waveKey(look) {
    return look.greenscreen ? "green_wave" : "wave_mode"
}
function offered(choices, look) {
    return choices.filter(c => look.greenscreen || c !== "wall")
}
// The short names of the waveform's switches, as S/W's.
var WAVE_NAMES = {
    wall: "ui.light.short.wave_wall",
    luma: "ui.light.mono.luma",
    parade: "ui.light.short.parade",
    red: "ui.light.mono.red",
    green: "ui.light.mono.green",
    blue: "ui.light.mono.blue"
}
// Where the wall's numbers help: a trace says it itself (owner, 15.12.2026).
var TRACES = ["wave", "scope"]
var MONOS = ["luma", "red", "green", "blue"]

// S/W from one signal: the weights of red, green and blue (Rec.709 luma or one channel).
var MONO_WEIGHTS = {
    luma: [0.2126, 0.7152, 0.0722],
    red: [1, 0, 0],
    green: [0, 1, 0],
    blue: [0, 0, 1]
}

function named(id) {
    return ALL.find(v => v.id === id)
}
