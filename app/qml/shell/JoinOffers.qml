import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// LF-05: two projects, or two days of a project, of one name are offered for joining; joining by
// hand is possible any time. Joining asks first and cannot be undone. The rules are the bridge's:
// this only lists the offers it gives and asks.
ColumnLayout {
    id: root

    // "project" or "day".
    property string kind: "project"
    // The project the days are in; empty for the days of every project. Unused for projects.
    property string project: ""
    // The bridge's offers (`joinOffers`) of any kind; the ones of this list are shown.
    property var offers: []
    // What can be chosen by hand: `[{id, label}]`; fewer than two hides the button.
    property var candidates: []
    // The offers only, no button for joining by hand.
    property bool offersOnly: false
    // Joins two entries of a kind the shell does not own (days): `pair` to the note shown after,
    // set by the module's page. Projects are joined here.
    property var join: null
    // What the last join left apart, shown below.
    property string note: ""
    // The pair that waits for the answer to the question.
    property var pending: null

    readonly property var shown: root.offers.filter(o => o.kind === root.kind && (root.kind === "project" || root.project === "" || o.project === root.project))
    readonly property bool manual: !root.offersOnly && root.candidates.length >= 2

    // Something was joined: the offers are read again by whoever holds them.
    signal joined()

    // Asks about two entries, by id and name.
    function ask(first, second, firstName, secondName, project) {
        root.pending = { first: first, second: second, project: project }
        confirm.question = Data.fill(Texts.t("ui.join.ask"), [firstName, secondName])
        confirm.open()
    }

    // Forgets the last join and its question (a kept page shows another project next).
    function reset() {
        root.note = ""
        root.pending = null
    }

    function run() {
        const pair = root.pending
        if (root.kind === "project") {
            const result = Data.parse(Shell.joinProjects(pair.first, pair.second))
            root.note = result ? root.notes(result) : Texts.t("ui.join.failed")
        } else {
            root.note = root.join(pair)
        }
        root.joined()
    }

    // "Drehtage: 2 · Takes: 14": what an entry holds, to tell entries of one name apart.
    function sizeText(days, takes) {
        return Data.fill(Texts.t("ui.join.size"), [days, takes])
    }

    // Days of one name are joined in the project, which the app offers there only when it can.
    function daysOffered() {
        const now = Data.parse(Shell.joinOffers()) ?? []
        return now.some(o => o.kind === "day")
    }

    // What joining left apart, after "Zusammengelegt."
    function notes(result) {
        let text = Texts.t("ui.join.done")
        if (result.off.length > 0) {
            text += " " + Texts.t("ui.join.off") + " " + result.off.join(", ")
        }
        if (result.lenses.length > 0) {
            text += " " + Texts.t("ui.join.lenses") + " " + result.lenses.join(", ")
        }
        if (root.daysOffered()) {
            text += " " + Texts.t("ui.join.hint")
        }
        return text
    }

    visible: root.shown.length > 0 || root.manual || root.note !== ""
    spacing: KanteStyle.unit(8)

    ConfirmDialog {
        id: confirm

        heading: Texts.t("ui.join")
        onAccepted: root.run()
    }

    // Made at its first opening, not with the page (NF-08).
    Loader {
        id: picker

        // No place in the list; the dialog shows on the overlay.
        visible: false
        active: false

        sourceComponent: KanteDialog {
            parent: QQC2.Overlay.overlay
            anchors.centerIn: parent
            modal: true
            size: KanteDialog.Size.Small
            title: Texts.t("ui.join.pick")
            standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
            acceptText: Texts.t("ui.join")
            rejectText: Texts.t("ui.cancel")
            acceptEnabled: firstBox.currentIndex !== secondBox.currentIndex
            onAccepted: {
                const a = root.candidates[firstBox.currentIndex]
                const b = root.candidates[secondBox.currentIndex]
                root.ask(a.id, b.id, a.label, b.label, root.project)
            }

            ColumnLayout {
                width: parent.width
                spacing: KanteStyle.unit(8)

                KanteComboBox {
                    id: firstBox

                    objectName: "join_first"
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(48)
                    model: root.candidates
                    textRole: "label"
                    currentIndex: 0
                }
                QQC2.Label {
                    text: Texts.t("ui.join.with")
                    color: KanteStyle.mutedTextColor
                }
                KanteComboBox {
                    id: secondBox

                    objectName: "join_second"
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(48)
                    model: root.candidates
                    textRole: "label"
                    currentIndex: 1
                }
            }
        }
    }

    Repeater {
        model: root.shown

        KanteButton {
            required property var modelData

            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(52)
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Quiet
            text: Data.fill(Texts.t("ui.join.offer"), [modelData.name,
                root.sizeText(modelData.older_size.days, modelData.older_size.takes),
                root.sizeText(modelData.younger_size.days, modelData.younger_size.takes)])
            onClicked: root.ask(modelData.older, modelData.younger, modelData.name, modelData.name, modelData.project)
        }
    }
    KanteButton {
        objectName: "joinByHand"
        visible: root.manual
        Layout.fillWidth: true
        Layout.preferredHeight: KanteStyle.unit(52)
        size: KanteButton.Size.Large
        emphasis: KanteButton.Emphasis.Quiet
        text: Texts.t(root.kind === "project" ? "ui.join.projects" : "ui.join.days")
        onClicked: {
            picker.active = true
            picker.item.open()
        }
    }
    QQC2.Label {
        visible: root.note !== ""
        Layout.fillWidth: true
        text: root.note
        color: KanteStyle.mutedTextColor
        wrapMode: Text.Wrap
    }
}
