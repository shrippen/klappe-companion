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
// Nextcloud's browser login: its card (`NextcloudLogin`) takes the grant and saves address and
// user; the app password comes here once, goes to the keystore, and is then checked like a
// typed one.
//
//   NextcloudLogin.accepted(password) ─► reload ─► Platform.writeSecret ─► check
ShellPage {
    id: page

    property var view: ({ url: "", user: "", secret_key: "", certificates: "roots", debug: false, offers: [] })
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
                klappeSync.drop()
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
    // The keystore holds a password for the saved account; the field's hint says so only then.
    property bool kept: false
    // The entry `kept` was asked for last.
    property string probed: ""
    Secret {
        id: known

        onGot: (password, key) => page.kept = key === page.view.secret_key
        onFailed: page.kept = false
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
    // One at a time: a second start would answer the first one's password. A sync started on
    // an earlier page still runs in the bridge (`Shell.syncing`), which refuses a second one.
    readonly property bool busy: page.result === "checking" || klappeSync.running
        || Shell.syncing || page.waiting || nextcloudLogin.waiting

    title: Texts.t("ui.account")

    // The answer stands at its button, in sight (QA Q4-09).
    onResultChanged: if (page.result !== "") { page.show(resultLabel) }

    onReload: {
        const last = page.view
        page.view = Data.parse(Shell.accountView()) ?? page.view
        // Only another account is put into the fields: a sync reads the page again while the
        // person types.
        if (page.view.url !== last.url || page.view.user !== last.user) {
            page.fillAccount()
        }
        klappeSync.reload()
        page.probe()
    }

    // Asks the keystore whether the saved account has a password; once for each account.
    function probe() {
        const key = page.view.secret_key
        if (key === page.probed) {
            return
        }
        page.probed = key
        if (key === "") {
            page.kept = false
            return
        }
        known.fetch(key)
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
        page.withPassword("sync", klappeSync.folderText())
    }

    // The answer of a check, or of a sync, which its card keeps.
    function answer(action, key) {
        if (action === "sync") {
            klappeSync.fail(key)
            return
        }
        page.result = key
    }

    function withPassword(action, link) {
        if (page.busy) {
            return
        }
        const typed = password.text
        if (action === "sync") {
            klappeSync.forget()
        }
        if (!Shell.setAccount(address.text, user.text)) {
            page.answer(action, Shell.error)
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
            page.answer(action, Shell.error)
            return
        }
        page.action = action
        if (action === "sync") {
            klappeSync.begin()
        } else if (action === "check") {
            page.result = "checking"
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
        klappeSync.clear()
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
            choose: path => klappeSync.choose(path)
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

    // The login has saved address and user: the password goes to the keystore and is checked
    // once, as a typed one.
    function takeNextcloud(secret) {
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
        page.answer(page.action, key)
    }

    Connections {
        target: Platform

        // A password left in the keystore is told: it would come back on the next sign-in.
        function onSecretDeleted(key, status) {
            if (page.deleting === "" || key !== page.deleting) {
                return
            }
            page.deleting = ""
            page.kept = false
            if (status !== Platform.SecretStatus.Ok) {
                page.result = "ui.account.keystore"
            }
        }

        function onSecretWritten(key, status) {
            if (key === page.view.secret_key && status === Platform.SecretStatus.Ok) {
                page.kept = true
            }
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

        function onAccountChecked(key) {
            page.result = key === "" ? "ok" : key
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

        NextcloudLogin {
            id: nextcloudLogin

            objectName: "nextcloudLogin"
            blocked: page.busy
            onAccepted: password => page.takeNextcloud(password)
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
                placeholderText: page.kept ? Texts.t("ui.account.password_kept") : ""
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

        KlappeSync {
            id: klappeSync

            objectName: "klappeSync"
            blocked: page.busy
            canPick: page.view.url !== ""
            onSyncRequested: page.sync()
            onPickRequested: page.pick()
            onAnswered: label => page.show(label)
        }
    }
}
