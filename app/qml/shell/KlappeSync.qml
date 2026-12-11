import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// The card "Klappe folder and sync" of the account page: the folder, its picker and the sync
// with the state of its answer. The page does the account and the password; it starts the sync
// when this card asks for it (`syncRequested`) and tells here what happened to it.
SectionCard {
    id: card

    // The folder of the open project's link and the shots found there.
    property var klappe: ({ folder: "", shots: 0 })
    // The answer of the last sync: "" none yet, "syncing", "ok", or the key of a failure.
    property string synced: ""
    // What the last sync found: {devices, refused, klappe, upload}; null before.
    property var report: null
    // Something else on the page runs: no second start.
    property bool blocked: false
    // The account has an address: the folders can be listed.
    property bool canPick: false
    // A sync started here is still out (one started on an earlier page is `Shell.syncing`).
    readonly property bool running: card.synced === "syncing"

    signal syncRequested()
    signal pickRequested()
    // The answer stands in sight: its label.
    signal answered(Item label)

    title: Texts.t("ui.klappe")

    onSyncedChanged: if (card.synced !== "") { card.answered(syncLabel) }

    // Reads the link again. A typed folder stays until the link changes: saving the account
    // reloads the page.
    function reload() {
        const before = card.klappe.folder
        card.klappe = Data.parse(Shell.klappeView()) ?? card.klappe
        if (card.klappe.folder !== before || folder.text === "") {
            folder.text = card.klappe.folder
        }
    }

    function choose(path) {
        folder.text = path
    }

    function folderText() {
        return folder.text
    }

    function begin() {
        card.synced = "syncing"
    }

    function fail(key) {
        card.synced = key
    }

    // The old report goes before the link is saved, also if that fails.
    function forget() {
        card.report = null
    }

    function clear() {
        card.synced = ""
        card.report = null
    }

    // A running sync whose password read was dropped: nothing runs, no answer comes.
    function drop() {
        card.synced = card.synced === "syncing" ? "" : card.synced
    }

    // How the result reads: running, good, up but with a warning (`partly`, as the session
    // decided), or failed.
    function syncTone() {
        if (card.synced === "syncing" || Shell.syncing) {
            return "busy"
        }
        if (card.synced !== "ok") {
            return "failed"
        }
        return card.report && card.report.partly ? "partly" : "ok"
    }

    // The failure, if any, then what the sync read: "Abgeglichen. Daten anderer Geräte: 2."
    // and what was left alone. A failed upload still read and saved the others' data.
    function syncText() {
        if (card.synced === "syncing" || Shell.syncing) {
            return Texts.t("ui.klappe.syncing")
        }
        let lines = card.synced === "ok" ? [] : [Texts.t(card.synced)]
        if (card.report) {
            lines.push(Data.fill(Texts.t("ui.klappe.synced"), [card.report.devices]))
            if (card.report.klappe !== "") {
                lines.push(Texts.t(card.report.klappe))
            }
            if (card.report.refused.length > 0) {
                lines.push(Data.fill(Texts.t("ui.klappe.refused"), [card.report.refused.join(", ")]))
            }
        }
        return lines.join("\n")
    }

    Connections {
        target: Shell

        function onKlappeSynced(answer) {
            const parsed = Data.parse(answer) ?? { key: "ui.error.server", report: null }
            card.report = parsed.report
            card.synced = parsed.key === "" ? "ok" : parsed.key
            card.klappe = Data.parse(Shell.klappeView()) ?? card.klappe
        }
    }

    QQC2.Label {
        Layout.fillWidth: true
        text: Texts.t("ui.klappe.hint")
        color: KanteStyle.mutedTextColor
        wrapMode: Text.Wrap
    }
    QQC2.Label {
        text: Texts.t("ui.klappe.folder")
        color: KanteStyle.mutedTextColor
        font: KanteStyle.labelFont()
    }
    KanteTextField {
        id: folder

        Layout.fillWidth: true
        inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
        placeholderText: Texts.t("ui.klappe.folder_hint")
    }
    QQC2.Label {
        visible: card.klappe.folder !== ""
        Layout.fillWidth: true
        text: Data.fill(Texts.t("ui.klappe.shots"), [card.klappe.shots])
        color: KanteStyle.mutedTextColor
        wrapMode: Text.Wrap
    }
    KanteButton {
        Layout.fillWidth: true
        size: KanteButton.Size.Large
        enabled: !card.blocked && card.canPick
        text: Texts.t("ui.klappe.pick")
        onClicked: card.pickRequested()
    }
    KanteButton {
        Layout.fillWidth: true
        size: KanteButton.Size.Large
        emphasis: KanteButton.Emphasis.Primary
        enabled: !card.blocked && folder.text.trim() !== ""
        text: Texts.t("ui.klappe.sync")
        onClicked: card.syncRequested()
    }
    QQC2.Label {
        id: syncLabel

        visible: card.synced !== "" || Shell.syncing
        Layout.fillWidth: true
        text: card.syncText()
        color: ({
            busy: KanteStyle.mutedTextColor,
            ok: KanteStyle.positiveTextColor,
            partly: KanteStyle.neutralTextColor,
            failed: KanteStyle.negativeTextColor
        })[card.syncTone()]
        wrapMode: Text.Wrap
    }
}
