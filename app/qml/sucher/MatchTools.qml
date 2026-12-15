import QtQuick
import Kante
import Companion.Bridge

// The buttons of the match with a film camera, where the quick switches stand else: the picture a
// step smaller or larger, kept, or back to what was.
Flow {
    id: tools

    property bool upright: false

    // -1 smaller, 1 larger.
    signal stepped(int way)
    signal done()
    signal cancelled()

    readonly property var buttons: [
        { name: "matchSmaller", text: "−", spoken: "ui.sucher.match.smaller", act: () => tools.stepped(-1) },
        { name: "matchLarger", text: "+", spoken: "ui.sucher.match.larger", act: () => tools.stepped(1) },
        { name: "matchDone", text: "✓", spoken: "ui.sucher.match.done", act: () => tools.done() },
        { name: "matchCancel", text: "×", spoken: "ui.cancel", act: () => tools.cancelled() }
    ]

    flow: upright ? Flow.TopToBottom : Flow.LeftToRight
    spacing: KanteStyle.unit(6)

    Repeater {
        model: tools.buttons

        KanteOverlayButton {
            required property var modelData

            objectName: modelData.name
            implicitHeight: KanteStyle.unit(48)
            implicitWidth: KanteStyle.unit(56)
            text: modelData.text
            Accessible.name: Texts.t(modelData.spoken)
            onClicked: modelData.act()
        }
    }
}
