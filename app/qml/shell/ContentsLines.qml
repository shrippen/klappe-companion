import QtQuick
import QtQuick.Layouts
import Kante

// What a file holds and what it lacks, as the session worded it (`Contents`): "2 Projekte, 1
// Drehtag, 6 Takes", below it one line per kind of data left out. Shown before the file is shared.
ColumnLayout {
    id: lines

    // `{has, without: [...]}`; null hides the lines.
    property var contents: null
    // Names the lines for tests: `<prefix>Has`, `<prefix>Without0`, ...
    property string prefix: ""

    visible: contents !== null && contents !== undefined
    spacing: 0

    Text {
        objectName: lines.prefix + "Has"
        visible: text !== ""
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        text: lines.contents ? lines.contents.has : ""
        color: KanteStyle.textColor
        font: KanteStyle.defaultFont
    }
    Repeater {
        model: lines.contents ? lines.contents.without : []

        Text {
            required property int index
            required property string modelData

            objectName: lines.prefix + "Without" + index
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: modelData
            color: KanteStyle.mutedTextColor
            font: KanteStyle.smallFont
        }
    }
}
