.pragma library

// The analysis views of the meter, in their fixed order (owner, 14.12.2026: five fixed views, kept
// in a list so they can be made free to choose later). `image`: it shows the picture itself and
// takes the upper area when the phone is upright; the others take the lower one. The vectorscope
// and S/W come with the views per pixel.
var ALL = [
    { id: "false_color", key: "ui.light.view.color", image: true },
    { id: "picture", key: "ui.light.view.picture", image: true },
    { id: "wave", key: "ui.light.view.wave", image: false }
]

// The views of the upper area (`true`) or the lower one.
function area(image) {
    return ALL.filter(v => v.image === image)
}

function named(id) {
    return ALL.find(v => v.id === id)
}

// The frames offered in the menu, width to height.
var FRAMES = [2.39, 1.85, 16 / 9, 4 / 3, 9 / 16]
