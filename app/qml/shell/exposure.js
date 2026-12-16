.pragma library

// The exposure moved by hand, in thirds of a stop from what the camera found (owner, 15.12.2026):
// what the wheel of both cameras shows while it sets it.

// As far as it goes up and down, in thirds.
const MOST = 9
const PARTS = ["", "⅓", "⅔"]

// The thirds the wheel offers, for a camera that can move `reach` stops.
function thirds(reach) {
    const most = Math.min(MOST, Math.floor(reach * 3 + 0.01))
    return Array.from({ length: 2 * most + 1 }, (_, i) => i - most)
}

// "+1⅓", "−⅔", "±0".
function text(thirds) {
    if (thirds === 0) {
        return "±0"
    }
    const size = Math.abs(thirds)
    const whole = Math.floor(size / 3)
    return (thirds > 0 ? "+" : "−") + (whole > 0 || size % 3 === 0 ? whole : "") + PARTS[size % 3]
}

// The switches over the picture (`ViewTools.ahead`): the first hands the wheel to the exposure and
// back, the others only while it has it. `held` null: the camera's always stands still.
function switches(state, word) {
    const first = { name: "exposureSwitch", key: "exposing", said: word("ui.camera.exposure") + (state.thirds === 0 ? "" : " " + text(state.thirds)),
        spoken: "ui.camera.exposure_spoken", on: state.exposing, next: !state.exposing }
    if (!state.exposing) {
        return [first]
    }
    const zero = { name: "exposureZero", key: "thirds", said: "±0", spoken: "ui.camera.exposure_zero", on: false, next: 0 }
    const hold = { name: "exposureHold", key: "held", text: "ui.camera.exposure_hold", spoken: "ui.camera.exposure_hold_spoken", on: state.held, next: !state.held }
    return state.held === null ? [first, zero] : [first, hold, zero]
}
