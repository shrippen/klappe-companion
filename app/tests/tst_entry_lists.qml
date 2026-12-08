import QtQuick
import QtTest
import Companion.Bridge

// The filter list and the lens list: the rows with their text, a reread on a change, the add
// button opening the right dialog.
TestCase {
    id: tc
    name: "EntryLists"
    width: 420
    height: 600
    when: windowShown

    Window {
        id: stage

        width: 420
        height: 600
        visible: true

        // The page cache of the app window: the last page opened, [name, props].
        property QtObject pages: QtObject {
            property var opened: []
            function open(from, name, props) { this.opened = [name, props] }
        }
    }

    readonly property string filters: JSON.stringify([
        { id: "f1", name: "ND 0.9", strengths: ["0.9", "1.2"] },
        { id: "f2", name: "Pol", strengths: [] }
    ])
    readonly property string lenses: JSON.stringify([
        { id: "l1", name: "Cooke 32", focal_mm: null, optics_text: "Sphärisch" },
        { id: "l2", name: "Zeiss 50", focal_mm: 50, optics_text: "Sphärisch" }
    ])

    function init() {
        stage.pages.opened = []
        Vfx.filterListJson = "[]"
        Vfx.lensListJson = "[]"
        Vfx.filterAdded = ""
    }

    function made(file) {
        const comp = Qt.createComponent("../qml/vfx/" + file)
        compare(comp.status, Component.Ready, comp.errorString())
        return createTemporaryObject(comp, stage.contentItem, { width: 400 })
    }

    // The first item below `item` with this accessible name.
    function named(item, name) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.accessibleName === name) {
                return child
            }
            const found = named(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    // The first item below `item` with this text and a `clicked` signal.
    function button(item, text) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.text === text && child.clicked !== undefined) {
                return child
            }
            const found = button(child, text)
            if (found) {
                return found
            }
        }
        return null
    }

    // The texts of all Text items below `item`.
    function texts(item, found) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.text !== undefined && child.elide !== undefined) {
                found.push(child.text)
            }
            texts(child, found)
        }
        return found
    }

    // The dialog in the data of `item` that has this property.
    function dialogWith(item, property) {
        for (let i = 0; i < item.data.length; i++) {
            if (item.data[i][property] !== undefined) {
                return item.data[i]
            }
        }
        return null
    }

    function test_filter_rows() {
        Vfx.filterListJson = filters
        const list = made("FilterList.qml")
        const first = named(list, "ND 0.9")
        verify(first, "a row per filter")
        verify(named(list, "Pol"))
        verify(texts(first, []).indexOf("0.9 1.2") >= 0, "the strengths")
        verify(texts(named(list, "Pol"), []).indexOf("ui.filter.without_strength") >= 0)
    }

    function test_lens_rows() {
        Vfx.lensListJson = lenses
        const list = made("LensList.qml")
        const row = named(list, "Cooke 32")
        verify(row, "a row per lens")
        verify(texts(row, []).indexOf("Sphärisch") >= 0, "the optics")
        // With a focal length the row joins it to the optics (the double's texts are keys).
        const focal = named(list, "Zeiss 50")
        verify(texts(focal, []).indexOf("ui.lens.summary") >= 0, "the focal length")
    }

    function test_change_rereads() {
        const flist = made("FilterList.qml")
        const llist = made("LensList.qml")
        compare(named(flist, "Pol"), null)
        Vfx.filterListJson = filters
        Vfx.lensListJson = lenses
        Shell.bump()
        verify(named(flist, "Pol"), "the filter list reads again")
        verify(named(llist, "Cooke 32"), "the lens list reads again")
    }

    function test_add_filter_asks_a_name() {
        const list = made("FilterList.qml")
        const add = button(list, "+ ui.filter.add")
        verify(add, "the add button")
        add.clicked()
        const dialog = dialogWith(list, "chosen").dialog
        verify(dialog, "the name dialog")
        tryVerify(() => dialog.opened)
        dialog.name = "Pol"
        dialog.accept()
        compare(Vfx.filterAdded, "Pol")
        compare(stage.pages.opened[0], "vfx/FilterPage", "the new filter's page")
        compare(stage.pages.opened[1].filterId, "filter-new")
    }

    function test_add_lens_opens_its_dialog() {
        const list = made("LensList.qml")
        const add = button(list, "+ ui.lens.add")
        verify(add, "the add button")
        add.clicked()
        const dialog = dialogWith(list, "made").dialog
        verify(dialog, "the lens dialog")
        tryVerify(() => dialog.opened)
    }

    // A list that is not visible (the settings page covered, the other tab) waits and reads
    // once when shown.
    function test_hidden_list_waits() {
        const list = made("FilterList.qml")
        list.visible = false
        Vfx.filterListJson = filters
        Shell.bump()
        compare(named(list, "Pol"), null)
        list.visible = true
        verify(named(list, "Pol"), "read when shown")
    }
}
