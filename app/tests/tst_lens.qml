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
        // The dialog is made at the tap; its holder sits in the cell's data.
        let dialog = null
        for (let i = 0; i < cell.data.length; i++) {
            if (cell.data[i].made !== undefined) {
                dialog = cell.data[i].dialog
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

    // Every text field below `item`, in order: name, focal length, squeeze.
    function fields(item, found) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.echoMode !== undefined && child.placeholderText !== undefined) {
                found.push(child)
            }
            fields(child, found)
        }
        return found
    }

    // The dialog of a lens cell, opened.
    function opened(cell) {
        named(cell, Texts.t("ui.lens.add")).clicked()
        for (let i = 0; i < cell.data.length; i++) {
            if (cell.data[i].made !== undefined) {
                tryVerify(() => cell.data[i].dialog && cell.data[i].dialog.opened)
                return cell.data[i].dialog
            }
        }
        return null
    }

    // QA Q2-06: focal length and optics are asked when the lens is made.
    function test_focal_and_anamorphic_squeeze_are_saved() {
        const comp = Qt.createComponent("../qml/vfx/LensCell.qml")
        const cell = createTemporaryObject(comp, stage.contentItem, {
            width: 400, row: { label: "Objektiv", value: null, kind: { lenses: [] } }
        })
        Vfx.lensMade = ""
        Vfx.lensEdits = []
        const dialog = opened(cell)
        verify(dialog, "the lens dialog")

        dialog.name = "Anamorphic"
        fields(dialog.contentItem, [])[1].text = "50"
        named(dialog.contentItem, Texts.t("vfx.optics.custom_squeeze")).clicked()
        fields(dialog.contentItem, [])[2].text = "1,5"
        dialog.accept()

        compare(Vfx.lensMade, "Anamorphic")
        compare(JSON.parse(Vfx.lensDetails), { focal_mm: 50, optics: "custom_squeeze", squeeze: 1.5 })
        compare(Vfx.lensEdits.length, 0, "made in one step, no later edit")
    }

    // Enter in the name field takes the same check as OK: no lens with a focal length lost.
    function test_enter_with_a_bad_focal_length_makes_nothing() {
        const comp = Qt.createComponent("../qml/vfx/LensCell.qml")
        const cell = createTemporaryObject(comp, stage.contentItem, {
            width: 400, row: { label: "Objektiv", value: null, kind: { lenses: [] } }
        })
        Vfx.lensMade = ""
        const dialog = opened(cell)

        dialog.name = "Anamorphic"
        fields(dialog.contentItem, [])[1].text = "50mm"
        fields(dialog.contentItem, [])[0].accepted()

        compare(Vfx.lensMade, "")
        verify(dialog.opened)
    }

    // A locked OK says why (handy test: it named no reason).
    function test_a_locked_ok_names_its_reason() {
        const comp = Qt.createComponent("../qml/vfx/LensCell.qml")
        const cell = createTemporaryObject(comp, stage.contentItem, {
            width: 400, row: { label: "Objektiv", value: null, kind: { lenses: [] } }
        })
        const dialog = opened(cell)
        const why = findChild(dialog.contentItem, "lensReason")
        verify(why, "reason line")

        verify(why.visible)
        compare(why.text, "ui.field.empty")

        dialog.name = "Anamorphic"
        verify(!why.visible)

        fields(dialog.contentItem, [])[1].text = "50mm"
        verify(why.visible)
        compare(why.text, "ui.lens.focal_bad")

        fields(dialog.contentItem, [])[1].text = "50"
        verify(!why.visible)
    }

    // A bad squeeze typed, then another optics chosen: the hidden field blocks nothing.
    function test_a_hidden_squeeze_does_not_block() {
        const comp = Qt.createComponent("../qml/vfx/LensCell.qml")
        const cell = createTemporaryObject(comp, stage.contentItem, {
            width: 400, row: { label: "Objektiv", value: null, kind: { lenses: [] } }
        })
        const dialog = opened(cell)

        dialog.name = "Anamorphic"
        named(dialog.contentItem, Texts.t("vfx.optics.custom_squeeze")).clicked()
        fields(dialog.contentItem, [])[2].text = "x"
        named(dialog.contentItem, Texts.t("vfx.optics.anamorphic_2")).clicked()

        verify(dialog.acceptEnabled)
    }

    // Name only: no edit, as before.
    function test_the_name_alone_is_enough() {
        const comp = Qt.createComponent("../qml/vfx/LensCell.qml")
        const cell = createTemporaryObject(comp, stage.contentItem, {
            width: 400, row: { label: "Objektiv", value: null, kind: { lenses: [] } }
        })
        Vfx.lensEdits = []
        const dialog = opened(cell)

        dialog.name = "32 mm"
        dialog.accept()

        compare(Vfx.lensMade, "32 mm")
        compare(JSON.parse(Vfx.lensDetails), {})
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
            if (cell.data[i].made !== undefined) {
                dialog = cell.data[i].dialog
            }
        }
        tryVerify(() => dialog.opened, 2000, "the dialog opens")
        const field = typed(dialog.contentItem)
        verify(field, "the name field")
        tryVerify(() => field.activeFocus, 2000, "the name field has the focus")
    }

    // QA Q4-15: "35mm" in the name proposes the focal length until one is typed.
    function test_the_name_proposes_the_focal_length() {
        const comp = Qt.createComponent("../qml/vfx/LensCell.qml")
        const cell = createTemporaryObject(comp, stage.contentItem, {
            width: 400, row: { label: "Objektiv", value: null, kind: { lenses: [] } }
        })
        const dialog = opened(cell)
        const [name, focal] = fields(dialog.contentItem, [])
        Vfx.focal = "35"
        name.textEdited()
        compare(Number(focal.text), 35)

        focal.text = "32"
        focal.textEdited()
        name.textEdited()

        compare(focal.text, "32", "the typed one stays")
        dialog.close()
        Vfx.focal = "null"
    }
}
