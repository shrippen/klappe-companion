import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge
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
    // What the backup holds and lacks (`Contents`).
    property var backupContents: null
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
        // Open points show as a warning in the step itself ("! 6 offen"), not as a check mark.
        if (page.openCount === 0) {
            page.mark("open", "done", Texts.t("ui.close.open_none"))
        } else {
            page.mark("open", "open", "")
        }
        page.syncStep()
    }

    // 2. Syncs when the project is linked and the account is there; the end comes as
    // `Shell.klappeSynced`, a failure goes on all the same.
    function syncStep() {
        const status = Data.parse(Shell.syncStatus())
        if (!status || !status.linked || Shell.startSyncKey() === "") {
            const account = (Data.parse(Shell.accountView())?.url ?? "") !== ""
            page.mark("sync", "skipped", Texts.t(account ? "ui.close.not_linked" : "ui.close.no_account"))
            page.files()
            return
        }
        page.mark("sync", "running", Texts.t("ui.klappe.syncing"))
        // A running sync may not hold the last inputs: it ends first, then an own one goes.
        page.syncQueued = Shell.syncing
        page.syncWaiting = true
        if (!page.syncQueued) {
            page.Window.window.requestSync()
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
            page.backupContents = Data.parse(Shell.backupContents())
            page.mark("backup", "done", Data.baseName(saved))
        } else {
            page.mark("backup", "failed", page.failText())
        }
        page.shareAndMark()
    }

    // 4. The files wait to be shared (below); 5. the session marks the day only with both of them.
    function shareAndMark() {
        const any = page.zipPath !== "" || page.backupPath !== ""
        page.mark("share", any ? "ready" : "skipped", any ? Texts.t("ui.close.share_hint") : "")
        const closed = Data.parse(Vfx.closeDay(page.start.shownDay, page.zipPath, page.backupPath))
        if (closed) {
            page.showClose(closed)
        } else {
            page.mark("mark", "failed", page.failText())
        }
        page.running = false
    }

    // The day's close `{state, text}`, above the steps and in its own.
    function showClose(close) {
        page.closeMark = close
        page.mark("mark", "done", close.text)
    }

    // The ZIP was shared or saved; a day that could not be marked stays so.
    function zipOut() {
        page.zipShared = true
        const close = page.closeMark ? Data.parse(Vfx.dayShared(page.start.shownDay)) : null
        if (close) {
            page.showClose(close)
        }
        page.sharedOne()
    }

    // The share step is done once every file there is was shared or saved.
    function sharedOne() {
        const waiting = (page.zipPath !== "" && !page.zipShared) || (page.backupPath !== "" && !page.backupShared)
        if (!waiting && page.states.share === "ready") {
            page.mark("share", "done", "")
        }
    }

    function stateText(state) {
        if (state === "open") {
            return Data.WARN_SIGN + Data.fill(Texts.t("ui.close.open_state"), [page.openCount])
        }
        const sign = state === "done" ? page.signDone : state === "failed" ? page.signFailed : state === "skipped" ? page.signSkipped : ""
        return sign + Texts.t("ui.close.state." + state)
    }

    function stateColor(state) {
        if (state === "failed") {
            return KanteStyle.negativeTextColor
        }
        if (state === "open") {
            return KanteStyle.warningColor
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
                page.Window.window.requestSync()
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
    // The shell found no password: no sync starts, so no end would come. Its message is told.
    Connections {
        target: page.Window.window

        function onSyncRefused(key) {
            if (page.syncWaiting) {
                page.syncEnded("failed", Texts.t(key))
            }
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
            objectName: "closeMark"
            visible: page.closeMark !== null
            Layout.fillWidth: true
            kind: page.closeMark?.state === "closed" ? KanteCallout.Kind.Ok : KanteCallout.Kind.Warn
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
                    visible: row.state === "open" && !page.running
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
            onFinished: page.zipOut()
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
        ContentsLines {
            visible: page.backupPath !== ""
            Layout.fillWidth: true
            contents: page.backupContents
            prefix: "closeBackup"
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
