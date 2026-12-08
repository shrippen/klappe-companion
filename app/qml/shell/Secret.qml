import QtQuick
import Companion.Platform

// The one place that fetches a password from the system's keystore. The answer is the password
// (`got`) or the key of the message to show (`failed`): "no password saved" apart from "the
// keystore does not answer". Every page and the shell fetch through it, so each tells the same.
//
//   fetch(key) ─► Platform.readSecret ─► got(password)
//                                    └─► failed("ui.account.no_password" | "ui.account.keystore", key)
QtObject {
    id: store

    // The entry asked for, while its answer is out; empty otherwise.
    property string pending: ""

    // `key` is the entry the password was read from: the one that asked checks it is still the one it needs.
    signal got(string password, string key)
    signal failed(string messageKey, string key)

    function fetch(key) {
        store.pending = key
        Platform.readSecret(key)
    }

    property QtObject watch: Connections {
        target: Platform

        function onSecretRead(key, status, secret) {
            if (store.pending === "" || key !== store.pending) {
                return
            }
            store.pending = ""
            if (status === Platform.SecretStatus.Ok) {
                store.got(secret, key)
                return
            }
            store.failed(status === Platform.SecretStatus.Missing
                ? "ui.account.no_password" : "ui.account.keystore", key)
        }
    }
}
