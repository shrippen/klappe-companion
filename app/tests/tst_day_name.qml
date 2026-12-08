import QtQuick
import QtTest
import Companion.Bridge

// QA Q1-03: the question for a new day has the next name in its field, not an example in its
// title.
TestCase {
    name: "DayName"
    width: 420
    height: 400
    when: windowShown

    Window {
        id: stage

        width: 420
        height: 400
        visible: true
    }

    function test_the_next_name_is_offered_in_the_field() {
        const comp = Qt.createComponent("../qml/shell/AddDialog.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const add = createTemporaryObject(comp, stage.contentItem, {
            label: Texts.t("ui.day.name"),
            propose: () => Vfx.dayProposal()
        })
        // The dialog is made at the first ask, inside a Loader of the data.
        add.ask()
        let naming = null
        for (let i = 0; i < add.data.length; i++) {
            if (add.data[i].item && add.data[i].item.chosen !== undefined) {
                naming = add.data[i].item
            }
        }
        verify(naming, "the name dialog")

        compare(naming.name, "DT06")
    }
}
