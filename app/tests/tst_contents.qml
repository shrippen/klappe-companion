import QtQuick
import QtQuick.Window
import QtTest
import Companion.Bridge

// QA Q4-08: before a backup or a ZIP is shared the page says what is in it and what is not, as the
// session worded it; the import says what it will ask.
TestCase {
    name: "Contents"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    Window {
        id: stage

        width: 420
        height: 800
        visible: true
    }

    Component {
        id: starter

        QtObject {
            property string shownDay: "day-1"
            property var day: null

            function jump(kind, id) {}
        }
    }

    function init() {
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        tryVerify(() => win.pages.settled, 15000)
    }

    function named(item, name) {
        if (item.objectName === name) {
            return item
        }
        const kids = item.contentItem && item.contentItem !== item ? [item.contentItem] : []
        for (const child of kids.concat(Array.from(item.children))) {
            const found = named(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    function test_the_settings_say_what_a_backup_holds_and_lacks() {
        Shell.contents = { has: "2 Projekte, 1 Drehtag, 6 Takes", without: ["Ohne die Dateien der Fotos, Sucherbilder und Sprachnotizen", "Ohne Lichtmessungen"] }
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem

        tryVerify(() => named(page, "backupHas")?.visible, 2000)
        tryCompare(named(page, "backupHas"), "text", "2 Projekte, 1 Drehtag, 6 Takes")
        compare(named(page, "backupWithout0").text, "Ohne die Dateien der Fotos, Sucherbilder und Sprachnotizen")
        compare(named(page, "backupWithout1").text, "Ohne Lichtmessungen")
    }

    function test_the_import_says_before_the_file_is_chosen_what_it_will_ask() {
        win.showPage("shell/SettingsPage", {})
        tryCompare(win.pageStack, "depth", 2, 2000)

        tryVerify(() => named(win.pageStack.currentItem, "importHint")?.visible, 2000)
        compare(named(win.pageStack.currentItem, "importHint").text, "ui.import.hint")
    }

    function test_the_export_says_what_the_zip_holds_and_lacks() {
        const start = createTemporaryObject(starter, this)
        start.day = {
            close: { state: "never", text: "" },
            contents: { has: "6 Takes, 2 Splats, 4 Fotos", without: ["Ohne Lichtmessungen"] }
        }
        const comp = Qt.createComponent("../qml/vfx/ExportPane.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const pane = createTemporaryObject(comp, stage.contentItem, { start: start, width: 420, height: 800 })

        compare(named(pane, "zipHas").text, "6 Takes, 2 Splats, 4 Fotos")
        compare(named(pane, "zipWithout0").text, "Ohne Lichtmessungen")
    }
}
