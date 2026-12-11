import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform

// Nextcloud's browser login (D-73): the card of the account page. It starts the login, shows the
// link, keeps the state of the wait, and saves address and user of the grant; the page gets the
// password.
//
//   start() ─► Shell.startNextcloudLogin(server, Platform.certificates())
//   ◄─ Shell.nextcloudLoginPage(url) ─► openLink(url)         (https:// only)
//   ◄─ Shell.nextcloudLoginGranted(url, user, password) ─► Shell.setAccount ─► accepted(password)
//   ◄─ Shell.nextcloudLoginFailed(key)           cancel() ends the wait
SectionCard {
    id: login

    // The state of the login: "" none, "waiting" for the browser, "ok" granted, or the key of
    // a failure.
    property string status: ""
    // The page the person confirms the access on.
    property string link: ""
    // Something else on the page runs: no second start.
    property bool blocked: false
    // Opens the link in the browser; the tests replace it.
    property var openLink: url => Qt.openUrlExternally(url)
    readonly property bool waiting: login.status === "waiting"

    // The grant is saved as the account (address and user); the app password comes once, for
    // the page to put into the keystore.
    signal accepted(string password)

    title: Texts.t("ui.account.nextcloud")

    // A login nobody waits for any more must not save an account.
    Component.onDestruction: {
        if (login.waiting) {
            Shell.cancelNextcloudLogin()
        }
    }

    function start() {
        if (login.blocked || nextcloudServer.text.trim() === "") {
            return
        }
        login.status = "waiting"
        login.link = ""
        Shell.startNextcloudLogin(nextcloudServer.text.trim(), Platform.certificates())
    }

    function cancel() {
        Shell.cancelNextcloudLogin()
        login.status = ""
        login.link = ""
    }

    function take(url, user, password) {
        if (!Shell.setAccount(url, user)) {
            login.status = Shell.error
            login.link = ""
            return
        }
        login.status = "ok"
        login.link = ""
        login.accepted(password)
    }

    Connections {
        target: Shell

        function onNextcloudLoginPage(url) {
            if (!login.waiting) {
                return
            }
            login.link = url
            if (url.startsWith("https://")) {
                login.openLink(url)
            }
        }

        function onNextcloudLoginGranted(url, user, password) {
            if (login.waiting) {
                login.take(url, user, password)
            }
        }

        function onNextcloudLoginFailed(key) {
            if (!login.waiting) {
                return
            }
            login.status = key
            login.link = ""
        }
    }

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
        enabled: !login.waiting
        inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
        placeholderText: Texts.t("ui.account.nextcloud_server_hint")
    }
    KanteButton {
        visible: !login.waiting
        Layout.fillWidth: true
        size: KanteButton.Size.Large
        emphasis: KanteButton.Emphasis.Primary
        enabled: !login.blocked && nextcloudServer.text.trim() !== ""
        text: Texts.t("ui.account.nextcloud_start")
        onClicked: login.start()
    }
    QQC2.Label {
        visible: login.waiting
        Layout.fillWidth: true
        text: Texts.t("ui.account.nextcloud_wait")
        color: KanteStyle.mutedTextColor
        wrapMode: Text.Wrap
    }
    QQC2.Label {
        visible: login.waiting && login.link !== ""
        Layout.fillWidth: true
        text: Texts.t("ui.account.nextcloud_link")
        color: KanteStyle.mutedTextColor
        wrapMode: Text.Wrap
    }
    KanteTextField {
        id: nextcloudLink

        objectName: "nextcloudLink"
        visible: login.waiting && login.link !== ""
        Layout.fillWidth: true
        readOnly: true
        text: login.link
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
        visible: login.waiting
        Layout.fillWidth: true
        size: KanteButton.Size.Large
        text: Texts.t("ui.account.nextcloud_cancel")
        onClicked: login.cancel()
    }
    QQC2.Label {
        visible: login.status !== "" && !login.waiting
        Layout.fillWidth: true
        text: login.status === "ok" ? Texts.t("ui.account.nextcloud_done")
            : Texts.t(login.status)
        color: login.status === "ok" ? KanteStyle.positiveTextColor
            : KanteStyle.negativeTextColor
        wrapMode: Text.Wrap
    }
}
