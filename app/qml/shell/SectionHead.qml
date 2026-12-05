import QtQuick
import QtQuick.Layouts
import Kante

// A section's title with its progress "4/6": the pill shows open or done by its mark and its
// role colour, never by colour alone (LF-60).
RowLayout {
    id: head

    property string title: ""
    property int done: 0
    property int total: 0
    property bool complete: false

    Layout.fillWidth: true
    spacing: KanteStyle.unit(8)

    KanteSectionLabel {
        Layout.fillWidth: true
        text: head.title
        rule: true
    }
    KantePill {
        visible: head.total > 0
        status: head.complete ? KantePill.State.Done : KantePill.State.Off
        text: head.done + "/" + head.total
    }
}
