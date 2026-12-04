import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "data.js" as Data

// The WebDAV account for the sync with Klappe (LF-70). Address and user go to the session; the
// password goes only to the system's keystore and, for the check, from there to the session,
// which holds it in memory only.
//
//   check ─► Vfx.setAccount ─► typed password? ─yes─► Platform.writeSecret ─┐
//                                              └─no──► Platform.readSecret ─┤
//            Vfx.checkAccount(password, Platform.certificates()) ◄──────────┘
//            ◄─ Vfx.accountChecked(key): "" connected, else the failure's text
VfxPage {
    id: page

    property var view: ({ url: "", user: "", secret_key: "" })
    // The keystore entry of the password, as the session names it for the saved address and user.
    property string secretKey: ""
    // The answer of the last check: "" none yet, "checking", "ok", or the key of a failure.
    property string result: ""
    // The typed password between handing it to the keystore and the check; then emptied.
    property string typed: ""

    title: Texts.t("ui.account")

    onReload: {
        page.view = Data.parse(Vfx.accountView()) ?? page.view
        address.text = page.view.url
        user.text = page.view.user
        password.text = ""
        page.result = ""
    }

    // The typed password is taken first: saving the account counts as a change, and the reload
    // that follows empties the field.
    function check() {
        const typed = password.text
        if (!Vfx.setAccount(address.text, user.text)) {
            page.result = Vfx.error
            return
        }
        // Read again here: the entry belongs to the address and user just saved.
        page.secretKey = (Data.parse(Vfx.accountView()) ?? page.view).secret_key
        page.result = "checking"
        password.text = ""
        if (typed !== "") {
            page.typed = typed
            Platform.writeSecret(page.secretKey, typed)
            return
        }
        Platform.readSecret(page.secretKey)
    }

    function connectWith(secret) {
        Vfx.checkAccount(secret, Platform.certificates())
    }

    Connections {
        target: Platform

        function onSecretWritten(key, status) {
            if (key !== page.secretKey) {
                return
            }
            const secret = page.typed
            page.typed = ""
            if (status !== Platform.SecretStatus.Ok) {
                page.result = "ui.account.keystore"
                return
            }
            page.connectWith(secret)
        }

        function onSecretRead(key, status, secret) {
            if (key !== page.secretKey) {
                return
            }
            if (status === Platform.SecretStatus.Missing) {
                page.result = "ui.account.no_password"
                return
            }
            if (status !== Platform.SecretStatus.Ok) {
                page.result = "ui.account.keystore"
                return
            }
            page.connectWith(secret)
        }
    }

    Connections {
        target: Vfx

        function onAccountChecked(key) {
            page.result = key === "" ? "ok" : key
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        SectionCard {
            title: Texts.t("ui.account")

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

                Layout.fillWidth: true
                echoMode: TextInput.Password
                inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
                placeholderText: Texts.t("ui.account.password_kept")
            }
            KanteButton {
                Layout.fillWidth: true
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                enabled: page.result !== "checking"
                text: Texts.t("ui.account.check")
                onClicked: page.check()
            }
            QQC2.Label {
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
        }
    }
}
