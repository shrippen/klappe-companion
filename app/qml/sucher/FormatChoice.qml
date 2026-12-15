import QtQuick
import Companion.Bridge
import "../licht"
import "../shell/data.js" as Data

// The project's camera format, which the focal lengths are seen on.
ChoiceList {
    id: choice

    property var formats: []

    signal changed()

    function read() {
        choice.formats = Data.parse(Sucher.formats()) ?? []
        choice.current = Data.parse(Sucher.format())?.name ?? ""
    }

    wide: true
    choices: choice.formats.map(f => ({ value: f.name, text: f.name }))
    Component.onCompleted: choice.read()
    onChosen: value => {
        const f = choice.formats.find(one => one.name === value)
        if (Sucher.setFormat(f.name, f.width_mm, f.height_mm)) {
            choice.read()
            choice.changed()
        }
    }
}
