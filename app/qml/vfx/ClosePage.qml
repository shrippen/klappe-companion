import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
import Companion.Platform
import "../shell/data.js" as Data
import "../shell"

// LF-76: the end of the shooting day in one flow: the open points, the sync with Klappe, the
// day's ZIP and a backup, sharing them, and the mark that the day was closed. Each step shows
// its state in words; none but the last stops the next (the mark is made only with both files).
// The flow can run again. No rule lives here: the session counts, syncs, writes and marks.
//
//   run ─▶ open ─▶ sync ─(Shell.klappeSynced)─▶ zip ─▶ backup ─▶ share ─▶ mark
VfxPage {
    id: page

    required property var start

    readonly property var order: ["open", "sync", "zip", "backup", "share", "mark"]
    readonly property string pendingState: "pending"
    readonly property string signDone: "✓ "
    readonly property string signFailed: "✕ "
    readonly property string signSkipped: "– "

    // The state of each step ("pending", "running", "done", "skipped", "failed") and its note.
    property var states: page.freshStates()
    property var notes: ({})
    property bool running: false
    property bool ran: false
    // The sync was asked for and its end is awaited.
    property bool syncWaiting: false
    property int openCount: 0
    property string zipPath: ""
    property string backupPath: ""
    // The person shared or saved the file.
    property bool zipShared: false
    property bool backupShared: false
    // A sync was already running: its end is awaited, then an own one starts.
    property bool syncQueued: false
    // The day's mark as the session gave it, null until the flow marked the day.
    property var closeMark: null

    title: Texts.t("ui.close")

    function freshStates() {
        const states = {}
        for (const step of page.order) {
            states[step] = page.pendingState
        }
        return states
    }

    // Sets one step; the objects are replaced so that the bindings notice.
    function mark(step, state, note) {
        const states = Object.assign({}, page.states)
        const notes = Object.assign({}, page.notes)
        states[step] = state
        notes[step] = note
        page.states = states
        page.notes = notes
    }

    function failText() {
        return Vfx.error !== "" ? Texts.t(Vfx.error) : Texts.t("ui.close.files_failed")
    }

    function run() {
        if (page.running) {
            return
        }
        page.running = true
        page.ran = true
        page.states = page.freshStates()
        page.notes = {}
        page.zipPath = ""
        page.backupPath = ""
        page.zipShared = false
        page.backupShared = false
        page.syncQueued = false
        page.closeMark = null
        page.openPoints()
    }

    // 1. The open points are told and never stop the close.
    function openPoints() {
        const view = Data.parse(Vfx.openView(page.start.shownDay))
        page.openCount = view ? view.items.length : 0
        const note = page.openCount === 0 ? Texts.t("ui.close.open_none") : Data.fill(Texts.t("ui.close.open_count"), [page.openCount])
        page.mark("open", "done", note)
        page.syncStep()
    }

    // 2. Syncs when the project is linked and the account is there; the end comes as
    // `Shell.klappeSynced`, a failure goes on all the same.
    function syncStep() {
        const status = Data.parse(Shell.syncStatus())
        if (!status || !status.linked || Shell.startSyncKey() === "") {
            page.mark("sync", "skipped", Texts.t("ui.close.sync_none"))
            page.files()
            return
        }
        page.mark("sync", "running", Texts.t("ui.klappe.syncing"))
        // A running sync may not hold the last inputs: it ends first, then an own one goes.
        page.syncQueued = Shell.syncing
        page.syncWaiting = true
        if (!page.syncQueued) {
            page.Window.window.syncNow()
        }
    }

    function syncEnded(state, note) {
        page.syncWaiting = false
        page.mark("sync", state, note)
        page.files()
    }

    // 3. The ZIP and the backup, each on its own: one failing does not stop the other.
    function files() {
        const made = Data.parse(Vfx.exportDay(page.start.shownDay))
        if (made) {
            page.zipPath = made.path
            page.mark("zip", "done", Data.baseName(made.path))
        } else {
            page.mark("zip", "failed", page.failText())
        }
        const saved = Shell.backup()
        if (saved !== "") {
            page.backupPath = saved
            page.mark("backup", "done", Data.baseName(saved))
        } else {
            page.mark("backup", "failed", page.failText())
        }
        page.shareAndMark()
    }

    // 4. The files wait to be shared (below); 5. the day is marked only with both of them.
    function shareAndMark() {
        const any = page.zipPath !== "" || page.backupPath !== ""
        page.mark("share", any ? "ready" : "skipped", any ? Texts.t("ui.close.share_hint") : "")
        if (page.zipPath === "" || page.backupPath === "") {
            page.mark("mark", "failed", Texts.t("ui.close.not_marked"))
            page.running = false
            return
        }
        const closed = Data.parse(Vfx.closeDay(page.start.shownDay))
        if (closed) {
            page.closeMark = closed
            page.mark("mark", "done", closed.text)
        } else {
            page.mark("mark", "failed", page.failText())
        }
        page.running = false
    }

    // The share step is done once every file there is was shared or saved.
    function sharedOne() {
        const waiting = (page.zipPath !== "" && !page.zipShared) || (page.backupPath !== "" && !page.backupShared)
        if (!waiting && page.states.share === "ready") {
            page.mark("share", "done", "")
        }
    }

    function stateText(state) {
        const sign = state === "done" ? page.signDone : state === "failed" ? page.signFailed : state === "skipped" ? page.signSkipped : ""
        return sign + Texts.t("ui.close.state." + state)
    }

    function stateColor(state) {
        if (state === "failed") {
            return KanteStyle.negativeTextColor
        }
        return state === "done" ? KanteStyle.positiveTextColor : KanteStyle.mutedTextColor
    }

    function showOpen() {
        page.Kirigami.PageStack.pop()
        page.start.openTab(2)
    }

    Connections {
        target: Shell

        function onKlappeSynced(answer) {
            if (!page.syncWaiting) {
                return
            }
            if (page.syncQueued) {
                page.syncQueued = false
                page.Window.window.syncNow()
                return
            }
            const result = Data.parse(answer)
            const key = result?.key ?? ""
            if (key !== "") {
                page.syncEnded("failed", Texts.t(key))
                return
            }
            page.syncEnded("done", Data.fill(Texts.t("ui.klappe.synced"), [result?.report?.devices ?? 0]))
        }
    }
    // The keystore gave no password: no sync starts, so no end would come.
    Connections {
        target: Platform

        function onSecretRead(key, status, secret) {
            if (!page.syncWaiting || key !== Shell.startSyncKey() || status === Platform.SecretStatus.Ok) {
                return
            }
            page.syncEnded("failed", Texts.t("ui.account.no_password"))
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(8)

        Text {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: Texts.t("ui.close.hint")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
        }
        KanteButton {
            objectName: "closeRun"
            enabled: !page.running
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            emphasis: KanteButton.Emphasis.Primary
            text: page.ran ? Texts.t("ui.close.again") : Texts.t("ui.close.run")
            onClicked: page.run()
        }
        KanteCallout {
            visible: page.closeMark !== null
            Layout.fillWidth: true
            kind: KanteCallout.Kind.Ok
            autoHide: false
            text: page.closeMark ? page.closeMark.text : ""
        }
        Repeater {
            model: page.order

            ColumnLayout {
                id: row

                required property string modelData
                readonly property string state: page.states[modelData]

                objectName: "closeStep_" + modelData
                Layout.fillWidth: true
                spacing: 0

                RowLayout {
                    Layout.fillWidth: true

                    Text {
                        Layout.fillWidth: true
                        text: Texts.t("ui.close.step." + row.modelData)
                        color: KanteStyle.strongTextColor
                        font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
                    }
                    Text {
                        objectName: "closeState"
                        text: page.stateText(row.state)
                        color: page.stateColor(row.state)
                        font: KanteStyle.labelFont()
                    }
                }
                Text {
                    objectName: "closeNote"
                    visible: text !== ""
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    text: page.notes[row.modelData] ?? ""
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.smallFont
                }
                KanteButton {
                    objectName: "showOpen"
                    visible: row.modelData === "open" && row.state === "done" && page.openCount > 0 && !page.running
                    Layout.topMargin: KanteStyle.unit(4)
                    text: Texts.t("ui.close.open_show")
                    onClicked: page.showOpen()
                }
            }
        }
        KanteSectionLabel {
            visible: page.zipPath !== ""
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(8)
            text: Texts.t("ui.close.step.zip")
            rule: true
        }
        ShareActions {
            objectName: "zipShare"
            visible: page.zipPath !== ""
            onFinished: {
                page.zipShared = true
                page.sharedOne()
            }
            path: page.zipPath
            fileName: page.zipPath !== "" ? Data.baseName(page.zipPath) : ""
            mime: "application/zip"
            shareText: Texts.t("ui.export.share")
        }
        KanteSectionLabel {
            visible: page.backupPath !== ""
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(8)
            text: Texts.t("ui.close.step.backup")
            rule: true
        }
        ShareActions {
            objectName: "backupShare"
            visible: page.backupPath !== ""
            onFinished: {
                page.backupShared = true
                page.sharedOne()
            }
            path: page.backupPath
            fileName: page.backupPath !== "" ? Data.baseName(page.backupPath) : ""
            mime: "application/json"
        }
    }
}
