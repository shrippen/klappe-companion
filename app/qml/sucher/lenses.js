.pragma library

// Usual focal lengths, engraved on the wheel of a zoom lens as far as they leave each other room.
const USUAL = [12, 18, 25, 35, 50, 85, 135, 200, 300, 500, 800, 1200]
// The nearest two numbers may stand, in octaves.
const ROOM = 0.28
// How far a phone can be matched; the session refuses what is beyond (`sucher/lenses.rs`).
const SCALE_MIN = 0.5
const SCALE_MAX = 2

// The numbers on a zoom lens from `min` to `max`: its ends, and the usual ones between.
function marks(min, max) {
    const apart = (a, b) => Math.abs(Math.log2(a / b)) >= ROOM
    const between = USUAL.filter(mm => mm > min && mm < max && apart(mm, min) && apart(mm, max))
    return [min].concat(between, [max])
}

// The one of the set nearest to `mm`, as a place in it.
function nearest(set, mm) {
    return set.reduce((best, one, i) => Math.abs(Math.log(one / mm)) < Math.abs(Math.log(set[best] / mm)) ? i : best, 0)
}

// `mm` as the lens can stand: in the set, or between the ends of the zoom, in tenths.
function held(lenses, mm) {
    if (lenses.kind === "zoom") {
        return Math.round(Math.max(lenses.zoom_min, Math.min(lenses.zoom_max, mm)) * 10) / 10
    }
    return lenses.set[nearest(lenses.set, mm)]
}

// The first lens after the start: near `mm`, and not wider than the phone's `widest` where the
// project has such a one.
function first(lenses, mm, widest) {
    if (lenses.kind === "zoom") {
        const near = held(lenses, mm)
        // Up to the next tenth: below `widest` the phone shows the picture smaller.
        return near >= widest ? near : held(lenses, Math.ceil(widest * 10) / 10)
    }
    const whole = lenses.set.filter(one => one >= widest)
    return held({ kind: lenses.kind, set: whole.length > 0 ? whole : lenses.set }, mm)
}

// How much larger the picture of a matched phone is than by its own word, in percent.
function matched(scale) {
    return Math.round((1 / scale - 1) * 1000) / 10
}
