import QtQuick
import Kante

// LF-78: who changed a take or splat last, "Zuletzt: VFX-Assistenz · 11:42", as the session
// worded it. Not there for something never edited.
Text {
    objectName: "whoLine"

    // The line from the view's `changed_by`; empty hides it.
    property string line: ""

    visible: line !== ""
    text: line
    elide: Text.ElideRight
    color: KanteStyle.mutedTextColor
    font: KanteStyle.labelFont()
}
