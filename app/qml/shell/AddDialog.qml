import QtQuick
import QtQuick.Controls as QQC2
import Kante
import Companion.Bridge
import "data.js" as Data

// "New" with a name (LF-04): asks for the name and calls `add`. A name that is taken is not made
// again; the existing one is offered, and `done` gets its id when the person takes it.
Item {
    id: root

    property string label: ""
    // The call that makes it: a name to the JSON of the bridge (`{id, existing}`), "" on failure.
    property var add: null
    // The name to offer in the field (QA Q1-03): a call to the bridge's JSON text, or null.
    property var propose: null
    // Shown below the name (`NameDialog.extra`).
    property Component extra: null
    property string offered: ""
    property string offeredName: ""

    // The id of the new entry, or of the existing one the person chose.
    signal done(string id)

    // The dialogs are made at their first use, not with the page (NF-08).
    function ask() {
        naming.active = true
        naming.item.name = root.propose ? (Data.parse(root.propose()) ?? "") : ""
        naming.item.open()
    }

    function make(name) {
        const made = Data.parse(root.add(name))
        if (!made) {
            return
        }
        if (!made.existing) {
            root.done(made.id)
            return
        }
        root.offered = made.id
        root.offeredName = name
        offer.active = true
        offer.item.open()
    }

    Loader {
        id: naming

        active: false

        sourceComponent: NameDialog {
            label: root.label
            extra: root.extra
            onChosen: name => root.make(name)
        }
    }
    Loader {
        id: offer

        active: false

        sourceComponent: KanteDialog {
            parent: QQC2.Overlay.overlay
            anchors.centerIn: parent
            modal: true
            size: KanteDialog.Size.Small
            title: Texts.t("ui.open")
            standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
            acceptText: Texts.t("ui.open")
            rejectText: Texts.t("ui.cancel")
            onAccepted: root.done(root.offered)

            QQC2.Label {
                width: parent.width
                text: Data.fill(Texts.t("ui.name.taken"), [root.offeredName])
                wrapMode: Text.Wrap
                color: KanteStyle.textColor
            }
        }
    }
}
