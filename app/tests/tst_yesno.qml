import QtQuick
import QtTest
import Kante
import Companion.Bridge

// QA Q1-06: a chosen "No" stands out like a chosen "Yes"; it is recorded too.
TestCase {
    name: "YesNoChosen"
    width: 420
    height: 120
    when: windowShown

    Window {
        id: stage

        width: 420
        height: 120
        visible: true
    }

    // The answer buttons below `item`: those with an accessible name.
    function answers(item) {
        let found = []
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.accessibleName !== undefined && child.accessibleName !== "") {
                found.push(child)
            }
            found = found.concat(answers(child))
        }
        return found
    }

    function test_a_chosen_no_looks_like_a_chosen_yes() {
        const comp = Qt.createComponent("../qml/vfx/YesNoCell.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const no = createTemporaryObject(comp, stage.contentItem, { width: 400, row: { label: "HDRI", value: false } })
        const yes = createTemporaryObject(comp, stage.contentItem, { width: 400, row: { label: "HDRI", value: true } })
        const chosen = (cell, text) => answers(cell).filter(b => b.visible && b.accessibleName === text)[0]

        const noButton = chosen(no, Texts.t("ui.no"))
        const yesButton = chosen(yes, Texts.t("ui.yes"))
        verify(noButton && yesButton)

        compare(String(noButton.color), String(yesButton.color))
        compare(String(noButton.color), String(KanteStyle.primaryColor))
    }
}
