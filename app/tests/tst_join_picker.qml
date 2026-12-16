import QtQuick
import QtTest
import QtQuick.Controls
import "../qml/shell"

// Joining two entries by hand: the dialog that picks them (LF-05).
TestCase {
    id: test

    name: "JoinPicker"
    width: 420
    height: 600
    when: windowShown

    Component {
        id: offers

        JoinOffers {
            width: 400
            candidates: [{ id: "a", label: "Eins" }, { id: "b", label: "Zwei" }]
        }
    }

    // NF-04: at least 48 high, as everything tapped on set.
    function test_both_choices_are_large_enough() {
        const list = createTemporaryObject(offers, test)
        const button = findChild(list, "joinByHand")
        button.clicked()
        for (const name of ["join_first", "join_second"]) {
            tryVerify(() => findChild(test.Overlay.overlay, name)?.visible, 2000)
            const box = findChild(test.Overlay.overlay, name)
            verify(box.height >= 48, name + " is " + box.height)
        }
    }
}
