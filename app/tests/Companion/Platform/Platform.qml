pragma Singleton
import QtQuick

// Test double of the platform's `Platform` (QML tests): no folders, no share dialog; a keystore
// that keeps secrets in memory and answers at once.
QtObject {
    id: platform

    enum SecretStatus { Ok, Missing, Failed }
    enum Turning { Upright, Free }
    enum Touch { Grain, Detent, Stop, Shutter }

    readonly property string dataDir: ""
    readonly property string outboxDir: ""
    // A test lets it have a share dialog.
    property bool canShare: false
    readonly property string language: "de"
    // The tests switch it to play a lost and a returning network.
    property bool online: true
    property var secrets: ({})
    // Holds the keystore's answers until `answer()`, as a slow keystore on a phone does.
    property bool slow: false
    property var pending: []
    // The keystore answers `Failed`, as a locked one does.
    property bool broken: false

    signal secretRead(string key, int status, string secret)
    signal secretWritten(string key, int status)
    signal secretDeleted(string key, int status)

    // The last file opened, [path, mime], and whether an app was found for it.
    property var opened: []
    property bool openable: true
    function open(path, mime) {
        platform.opened = [path, mime]
        return platform.openable
    }
    // The last file copied in (the desktop's photo picker).
    function copyIn(url) { return "import-1.json" }

    function certificates() { return "PEM" }

    // How the window may turn, as the pages last asked.
    property int turning: Platform.Turning.Upright
    function setTurning(turning) { platform.turning = turning }

    // What the hand felt, in order.
    property var felt: []
    function feel(touch) { platform.felt = platform.felt.concat([touch]) }

    // The size of the last picture `keepStill` was given, null for none yet, and the file it
    // writes; "" when the phone could not.
    property var kept: null
    property string still: "still-1.jpg"
    function keepStill(image) {
        platform.kept = { image: image }
        return platform.still
    }

    function readSecret(key) {
        if (platform.slow) {
            platform.pending.push({ key: key })
            return
        }
        if (platform.broken) {
            platform.secretRead(key, Platform.SecretStatus.Failed, "")
            return
        }
        const kept = platform.secrets[key]
        if (kept === undefined) {
            platform.secretRead(key, Platform.SecretStatus.Missing, "")
            return
        }
        platform.secretRead(key, Platform.SecretStatus.Ok, kept)
    }

    // Gives the held answers.
    function answer() {
        const held = platform.pending
        platform.pending = []
        platform.slow = false
        for (const call of held) {
            if (call.secret !== undefined) {
                platform.writeSecret(call.key, call.secret)
            } else {
                platform.readSecret(call.key)
            }
        }
    }

    function writeSecret(key, secret) {
        if (platform.slow) {
            platform.pending.push({ key: key, secret: secret })
            return
        }
        platform.secrets[key] = secret
        platform.secretWritten(key, Platform.SecretStatus.Ok)
    }

    // The keys deleted, in order.
    property var deleted: []
    // The keystore cannot delete.
    property bool deleteFails: false
    function deleteSecret(key) {
        platform.deleted = platform.deleted.concat([key])
        if (platform.deleteFails) {
            platform.secretDeleted(key, Platform.SecretStatus.Failed)
            return
        }
        delete platform.secrets[key]
        platform.secretDeleted(key, Platform.SecretStatus.Ok)
    }
    // The files given to the share sheet.
    property var shared: []
    function share(path, mime) {
        platform.shared = platform.shared.concat([path])
        return true
    }
    function deviceModel() { return "Test Phone" }
}
