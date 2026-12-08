import QtQuick
import Companion.Bridge
import Companion.Platform
import "data.js" as Data

// The move to one account per project, once at the first start after the update. The session
// has given the old account to the linked projects and names, for each old keystore entry, the
// entries to fill. This copies the password to each, deletes the old entry, and tells the
// session. A keystore that fails stops the move without telling: the next start does it again.
//
//   Shell.accountMoves ─► Secret.fetch(from) ─► Platform.writeSecret(each to)
//   ─► Platform.deleteSecret(from) ─► … ─► Shell.finishAccountMoves ─► finished
QtObject {
    id: mover

    // No move is left: done, or stopped on a keystore failure.
    property bool done: false
    property bool started: false
    property var moves: []
    // The keys the password still goes to, and the key whose answer is out.
    property var writes: []
    property string waitKey: ""
    property string password: ""
    // The session named a move at all: only then it is told that it ended.
    property bool any: false
    property bool failedHalf: false

    signal finished()

    function run() {
        if (mover.started) {
            return
        }
        mover.started = true
        mover.moves = Data.parse(Shell.accountMoves()) ?? []
        mover.any = mover.moves.length > 0
        mover.next()
    }

    function next() {
        if (mover.moves.length === 0) {
            if (mover.any && !mover.failedHalf) {
                Shell.finishAccountMoves()
            }
            mover.done = true
            mover.finished()
            return
        }
        store.fetch(mover.moves[0].from)
    }

    function advance() {
        mover.password = ""
        mover.waitKey = ""
        mover.moves = mover.moves.slice(1)
        mover.next()
    }

    // The keystore failed: what is copied stays; the old entry stays too.
    function stop() {
        mover.password = ""
        mover.waitKey = ""
        mover.failedHalf = true
        mover.moves = []
        mover.next()
    }

    function writeNext() {
        if (mover.writes.length === 0) {
            mover.waitKey = mover.moves[0].from
            Platform.deleteSecret(mover.waitKey)
            return
        }
        mover.waitKey = mover.writes[0]
        mover.writes = mover.writes.slice(1)
        Platform.writeSecret(mover.waitKey, mover.password)
    }

    property Secret store: Secret {
        id: store

        onGot: password => {
            mover.password = password
            mover.writes = mover.moves[0].to
            mover.writeNext()
        }
        // No password was saved: nothing to copy, the entry is not there.
        onFailed: key => key === "ui.account.no_password" ? mover.advance() : mover.stop()
    }

    property QtObject watch: Connections {
        target: Platform

        function onSecretWritten(key, status) {
            if (mover.waitKey === "" || key !== mover.waitKey) {
                return
            }
            if (status !== Platform.SecretStatus.Ok) {
                mover.stop()
                return
            }
            mover.writeNext()
        }

        function onSecretDeleted(key, status) {
            if (mover.waitKey === "" || key !== mover.waitKey) {
                return
            }
            if (status !== Platform.SecretStatus.Ok) {
                mover.stop()
                return
            }
            mover.advance()
        }
    }
}
