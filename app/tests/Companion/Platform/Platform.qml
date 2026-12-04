pragma Singleton
import QtQuick

// Test double of the platform's `Platform` (QML tests): no folders, no share dialog; a keystore
// that keeps secrets in memory and answers at once.
QtObject {
    id: platform

    enum SecretStatus { Ok, Missing, Failed }

    readonly property string dataDir: ""
    readonly property string outboxDir: ""
    readonly property bool canShare: false
    readonly property string language: "de"
    property var secrets: ({})

    signal secretRead(string key, int status, string secret)
    signal secretWritten(string key, int status)

    function certificates() { return "PEM" }

    function readSecret(key) {
        const kept = platform.secrets[key]
        if (kept === undefined) {
            platform.secretRead(key, Platform.SecretStatus.Missing, "")
            return
        }
        platform.secretRead(key, Platform.SecretStatus.Ok, kept)
    }

    function writeSecret(key, secret) {
        platform.secrets[key] = secret
        platform.secretWritten(key, Platform.SecretStatus.Ok)
    }
}
