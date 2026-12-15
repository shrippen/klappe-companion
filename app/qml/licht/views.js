.pragma library

// The analysis views of the meter, in their fixed order (owner, 14.12.2026: five fixed views, kept
// in a list so they can be made free to choose later). `image`: it shows the picture itself and
// takes the upper area when the phone is upright; the others take the lower one.
var ALL = [
    { id: "false_color", key: "ui.light.view.color", image: true },
    { id: "picture", key: "ui.light.view.picture", image: true },
    { id: "mono", key: "ui.light.view.mono", image: true },
    { id: "wave", key: "ui.light.view.wave", image: false },
    { id: "scope", key: "ui.light.view.scope", image: false }
]

// The choices of the views' menus: the look's key and its values, each with its text.
var TEMPLATES = ["wall", "arri", "red", "blackmagic", "smallhd"]
var WAVE_MODES = ["wall", "luma", "parade", "red", "green", "blue"]
var MONOS = ["luma", "red", "green", "blue"]

// S/W from one signal: the weights of red, green and blue (Rec.709 luma or one channel).
var MONO_WEIGHTS = {
    luma: [0.2126, 0.7152, 0.0722],
    red: [1, 0, 0],
    green: [0, 1, 0],
    blue: [0, 0, 1]
}

// The views of the upper area (`true`) or the lower one.
function area(image) {
    return ALL.filter(v => v.image === image)
}

function named(id) {
    return ALL.find(v => v.id === id)
}

// The frames offered in the menu, width to height, and their usual names ("" names it by number).
var FRAMES = [
    { ratio: 2.39, name: "" },
    { ratio: 1.85, name: "" },
    { ratio: 16 / 9, name: "16:9" },
    { ratio: 4 / 3, name: "4:3" },
    { ratio: 9 / 16, name: "9:16" }
]
