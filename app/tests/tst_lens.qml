import QtQuick
import QtTest
import Companion.Bridge

// QA Q1-02: a lens made from the take is chosen for it at once; the take is not left.
TestCase {
    name: "LensFromTake"
    width: 420
    height: 400
    when: windowShown

    Window {
        id: stage

        width: 420
        height: 400
        visible: true
    }

    SignalSpy {
        id: chosen

        signalName: "commit"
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

    // The first text field below `item`.
    function typed(item) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.echoMode !== undefined && child.placeholderText !== undefined) {
                return child
            }
            const found = typed(child)
            if (found) {
                return found
            }
        }
        return null
    }

    function test_a_lens_made_here_is_chosen() {
        const comp = Qt.createComponent("../qml/vfx/LensCell.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const cell = createTemporaryObject(comp, stage.contentItem, {
            width: 400, row: { label: "Objektiv", value: null, kind: { lenses: [] } }
        })
        chosen.target = cell
        Vfx.lensMade = ""

        const add = named(cell, Texts.t("ui.lens.add"))
        verify(add, "a way to make a lens on the take")
        add.clicked()
        // A dialog is no child item: it sits in the cell's data.
        let dialog = null
        for (let i = 0; i < cell.data.length; i++) {
            if (cell.data[i].chosen !== undefined && cell.data[i].name !== undefined) {
                dialog = cell.data[i]
            }
        }
        verify(dialog, "the name dialog")
        tryVerify(() => dialog.opened)
        dialog.name = "32 mm"
        dialog.accept()

        compare(Vfx.lensMade, "32 mm")
        compare(chosen.count, 1)
        compare(chosen.signalArguments[0][0], "lens-new")
    }

    // QA Q2: the name can be typed at once, without a tap into the field.
    function test_the_name_field_has_the_cursor() {
        const comp = Qt.createComponent("../qml/vfx/LensCell.qml")
        const cell = createTemporaryObject(comp, stage.contentItem, {
            width: 400, row: { label: "Objektiv", value: null, kind: { lenses: [] } }
        })
        stage.requestActivate()
        const add = named(cell, Texts.t("ui.lens.add"))

        mouseClick(add)

        let dialog = null
        for (let i = 0; i < cell.data.length; i++) {
            if (cell.data[i].chosen !== undefined && cell.data[i].name !== undefined) {
                dialog = cell.data[i]
            }
        }
        tryVerify(() => dialog.opened, 2000, "the dialog opens")
        const field = typed(dialog.contentItem)
        verify(field, "the name field")
        tryVerify(() => field.activeFocus, 2000, "the name field has the focus")
    }
}
