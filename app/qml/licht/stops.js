.pragma library

// What the false colour and the waveform of the light pages share.

// Far off from one stop on; what is good (the tolerance) comes with the view. The legend names both as
// fixed text: change it by hand with them (`TOLERANCE` in crates/licht).
var LIMIT = 1
var SCALE = ["< −1", "−1 … −1/3", "±1/3", "+1/3 … +1", "> +1"]
// The camera's grid: a kept page makes its cells before the first measurement.
var COLUMNS = 32
var ROWS = 24
// The picture is 4:3.
var RATIO = 4 / 3

// "+0,4": `number` words the amount in the language.
function text(value, number) {
    const tenth = Math.round(Math.abs(value) * 10) / 10
    const sign = tenth === 0 ? "" : (value > 0 ? "+" : "−")
    return sign + number(tenth)
}

// No cell measured.
function blank() {
    return Array(COLUMNS * ROWS).fill(null)
}
