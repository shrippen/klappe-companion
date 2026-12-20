import QtQuick
import QtTest
import Companion.Bridge
import "../qml/shell"

// A file that is no backup leaves the pages as they are; only a backup that is taken in sends
// them back to the start page.
TestCase {
    name: "ImportDialog"
    width: 420
    height: 600
    when: windowShown

    SignalSpy {
        id: reset

        signalName: "aboutToRun"
    }

    Component {
        id: make

        ImportDialog {
            file: "backup.json"
        }
    }

    function init() {
        Shell.backupReadable = true
        Shell.imported = 0
    }

    function run(box) {
        box.open()
        tryVerify(() => box.dialog.opened, 2000)
        box.dialog.run("merge")
    }

    function test_an_unreadable_file_changes_nothing() {
        const box = createTemporaryObject(make, this)
        reset.target = box
        reset.clear()
        Shell.backupReadable = false

        run(box)

        compare(reset.count, 0, "no step back to the start page")
        compare(Shell.imported, 0)
    }

    function test_a_backup_is_taken_in_after_the_step_back() {
        const box = createTemporaryObject(make, this)
        reset.target = box
        reset.clear()

        run(box)

        compare(reset.count, 1)
        compare(Shell.imported, 1)
    }
}
