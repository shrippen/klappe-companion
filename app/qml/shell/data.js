.pragma library

// Helpers for the pages: reading the bridge's JSON and turning typed text into values to save.
// No rule lives here: what is open, carried or warned about comes from the bridge.

// A text is saved at most this long after the last keystroke (NF-02).
var SAVE_DELAY_MS = 500
// ∞ of a distance: as the bridge takes it, and as shown and typed.
var INFINITE = "inf"
var INFINITE_SIGN = "∞"
// The moment of the call, as the bridge takes it for a time.
var NOW = "now"
// Before a warning that is no gap: "! Die Klappe kommt im Drehtag doppelt vor".
var WARN_SIGN = "! "
var CLOCK_FROM = 11
var CLOCK_TO = 16
var CLOCK_PATTERN = /^([01]?\d|2[0-3]):[0-5]\d$/

// The kind line of a template row: "Required · Carry-over · Number · only with Tripod", only
// what applies.
function kindLine(field, requiredText, carryText) {
    const parts = []
    if (field.required) {
        parts.push(requiredText)
    }
    if (field.carry) {
        parts.push(carryText)
    }
    parts.push(field.kind_text)
    if (field.shown_with) {
        parts.push(field.shown_with)
    }
    return parts.join(" · ")
}

function parse(text) {
    return text ? JSON.parse(text) : null
}

// The number a text means (comma or point): null for empty, undefined when it is no number.
function toNumber(text) {
    const clean = text.trim().replace(",", ".")
    if (clean === "") {
        return null
    }
    const number = Number(clean)
    return isNaN(number) ? undefined : number
}

// "21:30" of "2026-12-03T21:30:00+01:00".
function clock(stamp) {
    return stamp ? stamp.substring(CLOCK_FROM, CLOCK_TO) : ""
}

// A typed time is a time of day, "9:05" or "21:30".
function validClock(text) {
    return CLOCK_PATTERN.test(text)
}

// "9:05" -> "09:05", the form the bridge takes.
function padClock(text) {
    return text.length === 4 ? "0" + text : text
}

// The names of a choice's values for editing: "Band, Gravur".
function choicesText(options) {
    return options.map(o => o.value).join(", ")
}

// "Band, Gravur" -> ["Band", "Gravur"]
function toChoices(text) {
    return text.split(",").map(t => t.trim()).filter(t => t !== "")
}

// "100; 200; 400" -> ["100", "200", "400"]
function toSuggestions(text) {
    return text.split(";").map(t => t.trim()).filter(t => t !== "")
}

// A catalogue text with %1, %2 ... replaced by the given values.
function fill(template, values) {
    return values.reduce((text, value, i) => text.replace("%" + (i + 1), value), template)
}

// "2026-12-03" of "2026-12-03T21:30:00+01:00".
function dateOf(stamp) {
    return stamp ? stamp.substring(0, 10) : ""
}

// "03.12." of "2026-12-03", in the order of `format` (the catalogue's "%1.%2." has day, month).
function dayMonth(date, format) {
    return date ? fill(format, [date.substring(8, 10), date.substring(5, 7)]) : ""
}

// The date n days before or after "2026-12-03".
function addDays(date, n) {
    const day = new Date(date + "T12:00:00Z")
    day.setUTCDate(day.getUTCDate() + n)
    return day.toISOString().substring(0, 10)
}

// A time as the bridge takes it: date and clock, "2026-12-03 21:30".
function join(date, clock) {
    return date + " " + clock
}

// The file name of a path.
// True if `item` is `root` or lies below it.
function within(item, root) {
    for (let up = item; up; up = up.parent) {
        if (up === root) {
            return true
        }
    }
    return false
}

function baseName(path) {
    return path.substring(path.lastIndexOf("/") + 1)
}
