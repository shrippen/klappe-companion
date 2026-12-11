import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "data.js" as Data

// The sync of the open project (LF-70, E-19 to E-23): its WebDAV account and its Klappe folder.
// Each project has its own account and its own password entry; a project without one may take
// over the account of another. Address and user go to the session; the password goes only to
// the system's keystore and, for the check or the sync, from there to the session, which holds
// it in memory only.
//
//   check / sync ─► Shell.setAccount ─► typed password? ─yes─► Platform.writeSecret ─┐
//   (sync: also Shell.linkKlappe)                      └─no──► Platform.readSecret ─┤
//   Shell.checkAccount / Shell.syncKlappe(password, Platform.certificates()) ◄────────┘
//   ◄─ Shell.accountChecked(key) / Shell.klappeSynced({key, report})
//
// Nextcloud's browser login: this page saves address and user from the grant; the app
// password comes once, goes to the keystore, and is then checked like a typed one.
//
//   Shell.startNextcloudLogin(server, Platform.certificates())
//   ◄─ Shell.nextcloudLoginPage(url) ─► openLink(url)         (https:// only)
//   ◄─ Shell.nextcloudLoginGranted(url, user, password) ─► Shell.setAccount ─► reload
//      ─► Platform.writeSecret ─► check
//   ◄─ Shell.nextcloudLoginFailed(key)           Shell.cancelNextcloudLogin() ends the wait
ShellPage {
    id: page

    property var view: ({ url: "", user: "", secret_key: "", certificates: "roots", debug: false, offers: [] })
    property var klappe: ({ folder: "", shots: 0 })
    // The keystore reads of this page: the password for a check or sync, and the one of the
    // account that is taken over.
    Secret {
        id: secret

        onGot: (password, key) => {
            page.waiting = false
            // Another account since the read: its password is not this one's.
            if (key !== (Data.parse(Shell.accountView()) ?? page.view).secret_key) {
                // Nothing runs for the dropped read: the answer it waited for does not come.
                page.result = page.result === "checking" ? "" : page.result
                page.synced = page.synced === "syncing" ? "" : page.synced
                return
            }
            page.connectWith(password)
        }
        onFailed: key => {
            page.waiting = false
            page.keystoreFailed(key)
        }
    }
    Secret {
        id: adoptSecret

        onGot: password => page.takeOver(password)
        onFailed: key => {
            page.waiting = false
            page.result = key
        }
    }
    // The entry whose deletion is out (sign-out); empty otherwise.
    property string deleting: ""
    // The account on offer that is being taken over, null when none.
    property var offer: null

    // The keystore entry of the password, as the session names it for the saved address and user.
    property string secretKey: ""
    // The answer of the last check: "" none yet, "checking", "ok", or the key of a failure.
    property string result: ""
    // The typed password between handing it to the keystore and the check; then emptied.
    property string typed: ""
    // What the password is wanted for: "check", "sync" or "pick" (the folder picker).
    property string action: ""
    // The keystore was asked for or given the password, and has not answered yet. The folder
    // picker on top asks for the same entry; its answer is not this page's.
    property bool waiting: false
    // The answer of the last sync: "" none yet, "syncing", "ok", or the key of a failure.
    property string synced: ""
    // What the last sync found: {devices, refused, klappe, upload}; null before.
    property var report: null
    // One at a time: a second start would answer the first one's password. A sync started on
    // an earlier page still runs in the bridge (`Shell.syncing`), which refuses a second one.
    readonly property bool busy: page.result === "checking" || page.synced === "syncing"
        || Shell.syncing || page.waiting || page.nextcloud === "waiting"
    // The state of the Nextcloud login: "" none, "waiting" for the browser, "ok" granted, or
    // the key of a failure.
    property string nextcloud: ""
    // The page the person confirms the access on.
    property string nextcloudLink: ""
    // Opens the link in the browser; the tests replace it.
    property var openLink: url => Qt.openUrlExternally(url)

    title: Texts.t("ui.account")

    // The answer stands at its button, in sight (QA Q4-09).
    onResultChanged: if (page.result !== "") { page.show(resultLabel) }
    onSyncedChanged: if (page.synced !== "") { page.show(syncLabel) }

    // A login nobody waits for any more must not save an account.
    Component.onDestruction: {
        if (page.nextcloud === "waiting") {
            Shell.cancelNextcloudLogin()
        }
    }

    onReload: {
        const last = page.view
        page.view = Data.parse(Shell.accountView()) ?? page.view
        // Only another account is put into the fields: a sync reads the page again while the
        // person types.
        if (page.view.url !== last.url || page.view.user !== last.user) {
            page.fillAccount()
        }
        // A typed folder stays until the link changes: saving the account reloads the page.
        const before = page.klappe.folder
        page.klappe = Data.parse(Shell.klappeView()) ?? page.klappe
        if (page.klappe.folder !== before || folder.text === "") {
            folder.text = page.klappe.folder
        }
    }

    // The saved account into the fields; what was typed goes.
    function fillAccount() {
        address.text = page.view.url
        user.text = page.view.user
        password.text = ""
    }

    // The typed password is taken first: saving another account counts as a change, and the
    // reload that follows empties the field.
    function check() {
        page.withPassword("check", "")
    }

    // The folder is saved as the open project's link before the sync starts.
    function sync() {
        page.withPassword("sync", folder.text)
    }

    function withPassword(action, link) {
        if (page.busy) {
            return
        }
        const typed = password.text
        const answer = action === "sync" ? "synced" : "result"
        if (action === "sync") {
            page.report = null
        }
        if (!Shell.setAccount(address.text, user.text)) {
            page[answer] = Shell.error
            return
        }
        // Read again here: the entry belongs to the address and user just saved. Another
        // account was never checked: the old answer goes, also if the link below fails.
        const key = (Data.parse(Shell.accountView()) ?? page.view).secret_key
        if (key !== page.secretKey) {
            page.result = ""
        }
        page.secretKey = key
        if (link !== "" && !Shell.linkKlappe(link)) {
            page[answer] = Shell.error
            return
        }
        page.action = action
        if (action !== "pick") {
            page[answer] = action === "check" ? "checking" : "syncing"
        }
        password.text = ""
        if (typed !== "") {
            page.typed = typed
            page.waiting = true
            Platform.writeSecret(page.secretKey, typed)
            return
        }
        // The picker reads the password itself.
        if (action === "pick") {
            page.openFolders()
            return
        }
        page.waiting = true
        secret.fetch(page.secretKey)
    }

    // The host of an address: "https://cloud.example/dav/" gives "cloud.example".
    function host(url) {
        return url.replace(/^https:\/\//, "").split("/")[0]
    }

    // Takes the account of another project: its password is read first, then the account is
    // saved here and the password goes to the entry of this project.
    function adopt(offer) {
        if (page.busy) {
            return
        }
        page.offer = offer
        page.waiting = true
        adoptSecret.fetch(offer.secret_key)
    }

    function takeOver(password) {
        const offer = page.offer
        page.offer = null
        if (!Shell.adoptAccount(offer.project)) {
            page.waiting = false
            page.result = Shell.error
            return
        }
        page.reload()
        page.secretKey = page.view.secret_key
        page.action = "check"
        page.result = "checking"
        page.typed = password
        Platform.writeSecret(page.secretKey, password)
    }

    // Signs this project out: its account and its password entry go, the other projects keep theirs.
    function signOut() {
        if (page.busy) {
            return
        }
        const key = page.view.secret_key
        if (!Shell.clearAccount()) {
            page.result = Shell.error
            return
        }
        page.result = ""
        page.synced = ""
        page.report = null
        page.deleting = key
        Platform.deleteSecret(key)
    }

    // The account is saved and its password kept: the picker lists the folders with it.
    function pick() {
        page.withPassword("pick", "")
    }

    function openFolders() {
        page.push("FolderPage", {
            secretKey: page.secretKey,
            choose: path => { folder.text = path }
        })
    }

    function connectWith(secret) {
        if (page.action === "pick") {
            page.openFolders()
            return
        }
        if (page.action === "sync") {
            Shell.syncKlappe(secret, Platform.certificates())
            return
        }
        Shell.checkAccount(secret, Platform.certificates())
    }

    function startNextcloud() {
        if (page.busy || nextcloudServer.text.trim() === "") {
            return
        }
        page.nextcloud = "waiting"
        page.nextcloudLink = ""
        Shell.startNextcloudLogin(nextcloudServer.text.trim(), Platform.certificates())
    }

    function cancelNextcloud() {
        Shell.cancelNextcloudLogin()
        page.nextcloud = ""
        page.nextcloudLink = ""
    }

    // This page takes the grant: it saves address and user, the password goes to the keystore
    // and is checked once, as a typed one.
    function takeNextcloud(url, user, secret) {
        if (!Shell.setAccount(url, user)) {
            page.nextcloud = Shell.error
            page.nextcloudLink = ""
            return
        }
        page.nextcloud = "ok"
        page.nextcloudLink = ""
        page.reload()
        // Also for the account of before: a password typed earlier must not follow the new one.
        page.fillAccount()
        page.secretKey = page.view.secret_key
        page.action = "check"
        page.result = "checking"
        page.typed = secret
        page.waiting = true
        Platform.writeSecret(page.secretKey, secret)
    }

    // A keystore failure ends what waited for the password.
    function keystoreFailed(key) {
        if (page.action === "sync") {
            page.synced = key
            return
        }
        page.result = key
    }

    // How the result reads: running, good, up but with a warning (`partly`, as the session
    // decided), or failed.
    function syncTone() {
        if (page.synced === "syncing" || Shell.syncing) {
            return "busy"
        }
        if (page.synced !== "ok") {
            return "failed"
        }
        return page.report && page.report.partly ? "partly" : "ok"
    }

    // The failure, if any, then what the sync read: "Abgeglichen. Daten anderer Geräte: 2."
    // and what was left alone. A failed upload still read and saved the others' data.
    function syncText() {
        if (page.synced === "syncing" || Shell.syncing) {
            return Texts.t("ui.klappe.syncing")
        }
        let lines = page.synced === "ok" ? [] : [Texts.t(page.synced)]
        if (page.report) {
            lines.push(Data.fill(Texts.t("ui.klappe.synced"), [page.report.devices]))
            if (page.report.klappe !== "") {
                lines.push(Texts.t(page.report.klappe))
            }
            if (page.report.refused.length > 0) {
                lines.push(Data.fill(Texts.t("ui.klappe.refused"), [page.report.refused.join(", ")]))
            }
        }
        return lines.join("\n")
    }

    Connections {
        target: Platform

        // A password left in the keystore is told: it would come back on the next sign-in.
        function onSecretDeleted(key, status) {
            if (page.deleting === "" || key !== page.deleting) {
                return
            }
            page.deleting = ""
            if (status !== Platform.SecretStatus.Ok) {
                page.result = "ui.account.keystore"
            }
        }

        function onSecretWritten(key, status) {
            if (!page.waiting || key !== page.secretKey) {
                return
            }
            page.waiting = false
            const secret = page.typed
            page.typed = ""
            if (status !== Platform.SecretStatus.Ok) {
                page.keystoreFailed("ui.account.keystore")
                return
            }
            page.connectWith(secret)
        }
    }

    Connections {
        target: Shell

        function onNextcloudLoginPage(url) {
            if (page.nextcloud !== "waiting") {
                return
            }
            page.nextcloudLink = url
            if (url.startsWith("https://")) {
                page.openLink(url)
            }
        }

        function onNextcloudLoginGranted(url, user, secret) {
            if (page.nextcloud === "waiting") {
                page.takeNextcloud(url, user, secret)
            }
        }

        function onNextcloudLoginFailed(key) {
            if (page.nextcloud !== "waiting") {
                return
            }
            page.nextcloud = key
            page.nextcloudLink = ""
        }

        function onAccountChecked(key) {
            page.result = key === "" ? "ok" : key
        }

        function onKlappeSynced(answer) {
            const parsed = Data.parse(answer) ?? { key: "ui.error.server", report: null }
            page.report = parsed.report
            page.synced = parsed.key === "" ? "ok" : parsed.key
            page.klappe = Data.parse(Shell.klappeView()) ?? page.klappe
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        SectionCard {
            visible: page.view.offers.length > 0
            title: Texts.t("ui.account.adopt_title")

            Repeater {
                model: page.view.offers

                RowLayout {
                    id: offerRow

                    required property var modelData

                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(8)

                    QQC2.Label {
                        Layout.fillWidth: true
                        text: Data.fill(Texts.t("ui.account.adopt"), [offerRow.modelData.name,
                            offerRow.modelData.user + "@" + page.host(offerRow.modelData.url)])
                        color: KanteStyle.textColor
                        wrapMode: Text.Wrap
                    }
                    KanteButton {
                        objectName: "adopt"
                        size: KanteButton.Size.Large
                        enabled: !page.busy
                        text: Texts.t("ui.account.adopt_do")
                        onClicked: page.adopt(offerRow.modelData)
                    }
                }
            }
        }

        SectionCard {
            title: Texts.t("ui.account.nextcloud")

            QQC2.Label {
                Layout.fillWidth: true
                text: Texts.t("ui.account.nextcloud_hint")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
            QQC2.Label {
                text: Texts.t("ui.account.nextcloud_server")
                color: KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
            }
            KanteTextField {
                id: nextcloudServer

                objectName: "nextcloudServer"
                Layout.fillWidth: true
                enabled: page.nextcloud !== "waiting"
                inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
                placeholderText: Texts.t("ui.account.nextcloud_server_hint")
            }
            KanteButton {
                visible: page.nextcloud !== "waiting"
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                enabled: !page.busy && nextcloudServer.text.trim() !== ""
                text: Texts.t("ui.account.nextcloud_start")
                onClicked: page.startNextcloud()
            }
            QQC2.Label {
                visible: page.nextcloud === "waiting"
                Layout.fillWidth: true
                text: Texts.t("ui.account.nextcloud_wait")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
            QQC2.Label {
                visible: page.nextcloud === "waiting" && page.nextcloudLink !== ""
                Layout.fillWidth: true
                text: Texts.t("ui.account.nextcloud_link")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
            KanteTextField {
                id: nextcloudLink

                objectName: "nextcloudLink"
                visible: page.nextcloud === "waiting" && page.nextcloudLink !== ""
                Layout.fillWidth: true
                readOnly: true
                text: page.nextcloudLink
            }
            KanteButton {
                visible: nextcloudLink.visible
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.account.nextcloud_copy")
                onClicked: {
                    nextcloudLink.selectAll()
                    nextcloudLink.copy()
                }
            }
            KanteButton {
                visible: page.nextcloud === "waiting"
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                text: Texts.t("ui.account.nextcloud_cancel")
                onClicked: page.cancelNextcloud()
            }
            QQC2.Label {
                visible: page.nextcloud !== "" && page.nextcloud !== "waiting"
                Layout.fillWidth: true
                text: page.nextcloud === "ok" ? Texts.t("ui.account.nextcloud_done")
                    : Texts.t(page.nextcloud)
                color: page.nextcloud === "ok" ? KanteStyle.positiveTextColor
                    : KanteStyle.negativeTextColor
                wrapMode: Text.Wrap
            }
        }

        SectionCard {
            title: Texts.t("ui.account.other")

            QQC2.Label {
                Layout.fillWidth: true
                text: Texts.t("ui.account.hint")
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
            QQC2.Label {
                text: Texts.t("ui.account.url")
                color: KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
            }
            KanteTextField {
                id: address

                objectName: "address"
                Layout.fillWidth: true
                inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
                placeholderText: Texts.t("ui.account.url_hint")
            }
            QQC2.Label {
                text: Texts.t("ui.account.user")
                color: KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
            }
            KanteTextField {
                id: user

                objectName: "user"
                Layout.fillWidth: true
                inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
            }
            QQC2.Label {
                text: Texts.t("ui.account.password")
                color: KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
            }
            KanteTextField {
                id: password

                objectName: "password"
                Layout.fillWidth: true
                echoMode: TextInput.Password
                inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
                placeholderText: Texts.t("ui.account.password_kept")
            }
            // Debug builds only: a test server with a self-signed certificate.
            KanteSwitch {
                visible: page.view.debug
                Layout.fillWidth: true
                text: Texts.t("ui.account.any_certificate")
                checked: page.view.certificates === "off"
                onToggled: {
                    if (!Shell.setCertificates(checked ? "off" : "roots")) {
                        page.result = Shell.error
                    }
                }
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                enabled: !page.busy
                text: Texts.t("ui.account.check")
                onClicked: page.check()
            }
            QQC2.Label {
                id: resultLabel

                objectName: "accountResult"
                visible: page.result !== ""
                Layout.fillWidth: true
                text: page.result === "checking" ? Texts.t("ui.account.checking")
                    : page.result === "ok" ? Texts.t("ui.account.ok")
                    : Texts.t(page.result)
                color: page.result === "ok" ? KanteStyle.positiveTextColor
                    : page.result === "checking" ? KanteStyle.mutedTextColor
                    : KanteStyle.negativeTextColor
                wrapMode: Text.Wrap
            }
            KanteButton {
                objectName: "signOut"
                visible: page.view.url !== ""
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                enabled: !page.busy
                text: Texts.t("ui.account.signout")
                onClicked: page.signOut()
            }
        }

        SectionCard {
            title: Texts.t("ui.klappe")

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
                visible: page.klappe.folder !== ""
                Layout.fillWidth: true
                text: Data.fill(Texts.t("ui.klappe.shots"), [page.klappe.shots])
                color: KanteStyle.mutedTextColor
                wrapMode: Text.Wrap
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                enabled: !page.busy && page.view.url !== ""
                text: Texts.t("ui.klappe.pick")
                onClicked: page.pick()
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                enabled: !page.busy && folder.text.trim() !== ""
                text: Texts.t("ui.klappe.sync")
                onClicked: page.sync()
            }
            QQC2.Label {
                id: syncLabel

                visible: page.synced !== "" || Shell.syncing
                Layout.fillWidth: true
                text: page.syncText()
                color: ({
                    busy: KanteStyle.mutedTextColor,
                    ok: KanteStyle.positiveTextColor,
                    partly: KanteStyle.neutralTextColor,
                    failed: KanteStyle.negativeTextColor
                })[page.syncTone()]
                wrapMode: Text.Wrap
            }
        }
    }
}
