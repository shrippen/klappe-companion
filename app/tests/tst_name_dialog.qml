import QtQuick
import QtTest
import Companion.Bridge
import "../qml/shell"

// A name typed at once goes into the field and replaces the old one (handy test: the take number
// stayed as it was until the field was tapped).
TestCase {
    name: "NameDialog"
    width: 420
    height: 600
    when: windowShown

    Component {
        id: make

        NameDialog {
            label: "Number"
            allowed: "digits"
        }
    }

    function field(box) {
        return box.dialog.contentItem.children[0].children[0]
    }

    function test_typing_replaces_the_old_value() {
        const box = createTemporaryObject(make, this, { name: "3" })
        box.open()
        tryVerify(() => box.dialog.opened, 2000)

        const f = findChild(box.dialog, "nameField")
        verify(f, "field")
        verify(f.activeFocus, "focus sits in the field")
        compare(f.selectedText, "3", "old value selected")

        keyClick(Qt.Key_7)
        compare(f.text, "7")
        box.dialog.close()
    }

    // The locked OK says why (handy test: it named no reason).
    function test_an_empty_field_says_why_ok_is_locked() {
        const box = createTemporaryObject(make, this, { name: "" })
        box.open()
        tryVerify(() => box.dialog.opened, 2000)
        const why = findChild(box.dialog, "nameReason")
        verify(why, "reason line")

        verify(why.visible)
        compare(why.text, "ui.field.empty")

        keyClick(Qt.Key_5)

        verify(!why.visible)
        box.dialog.close()
    }
}
