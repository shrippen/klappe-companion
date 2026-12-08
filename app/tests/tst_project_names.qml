import QtQuick
import QtTest
import Companion.Bridge

// QA Q2-07: a rename onto a taken name is offered, not done; two projects of one name show
// their days and takes; after joining projects a hint names the second step.
TestCase {
    name: "ProjectNames"
    width: 420
    height: 800
    when: windowShown

    Window {
        id: stage

        width: 420
        height: 800
        visible: true
    }

    function init() {
        Shell.templates = {
            "ui.name.taken": "„%1“ gibt es schon.",
            "ui.join.size": "Tage %1, Takes %2",
            "ui.join.offer": "„%1“ zweimal (%2 und %3)",
            "ui.join.done": "Zusammengelegt.",
            "ui.join.hint": "Drehtage gleichen Namens im Projekt."
        }
    }

    function cleanup() {
        Shell.templates = ({})
        Shell.joinOffersJson = "[]"
        Shell.renameAnswer = ""
        Shell.renamed = ""
    }

    function make(url, properties) {
        const comp = Qt.createComponent(url)
        compare(comp.status, Component.Ready, comp.errorString())

        return createTemporaryObject(comp, stage.contentItem, properties)
    }

    // The first object below `item` that has the property `name`; dialogs sit in the data.
    function withProperty(item, name) {
        for (let i = 0; i < item.data.length; i++) {
            const child = item.data[i]
            if (child[name] !== undefined) {
                return child
            }
            const found = child.data ? withProperty(child, name) : null
            if (found) {
                return found
            }
        }
        return null
    }

    function test_a_rename_onto_a_taken_name_asks() {
        const add = make("../qml/shell/AddDialog.qml", {
            label: "Projekt",
            add: name => Shell.renameProject("p2", name)
        })
        Shell.renameAnswer = JSON.stringify({ id: "p1", existing: true })
        let done = ""
        add.done.connect(id => { done = id })

        add.make("Nachtfalter")

        compare(Shell.renamed, "Nachtfalter")
        compare(add.offered, "p1")
        compare(add.offeredName, "Nachtfalter")
        compare(done, "")
    }

    function test_two_offers_of_one_name_show_their_size() {
        const offers = [{
            kind: "project", project: "a", older: "a", younger: "b", name: "Nachtfalter",
            older_size: { days: 2, takes: 14 }, younger_size: { days: 1, takes: 3 }
        }]
        const list = make("../qml/shell/JoinOffers.qml", { kind: "project", offers: offers })

        const text = list.children.map(c => c.text).find(t => t && t.indexOf("zweimal") >= 0)

        compare(text, "„Nachtfalter“ zweimal (Tage 2, Takes 14 und Tage 1, Takes 3)")
    }

    // The dialogs made at first open take no place in the list (#146 review): the first offer
    // stands at the top.
    function test_the_first_offer_stands_at_the_top() {
        const offers = [{
            kind: "project", project: "a", older: "a", younger: "b", name: "Nachtfalter",
            older_size: { days: 2, takes: 14 }, younger_size: { days: 1, takes: 3 }
        }]
        const list = make("../qml/shell/JoinOffers.qml", { kind: "project", offers: offers })

        const offer = list.children.find(c => c.text && c.text.indexOf("zweimal") >= 0)

        tryCompare(offer, "y", 0)
    }

    function test_joining_projects_hints_at_days_of_one_name() {
        const list = make("../qml/shell/JoinOffers.qml", { kind: "project" })
        list.pending = { first: "a", second: "b", project: "a" }
        Shell.joinOffersJson = JSON.stringify([{ kind: "day", name: "DT01" }])

        list.run()

        verify(list.note.indexOf("Drehtage gleichen Namens") >= 0, list.note)
    }

    function test_joining_projects_without_days_to_join_has_no_hint() {
        const list = make("../qml/shell/JoinOffers.qml", { kind: "project" })
        list.pending = { first: "a", second: "b", project: "a" }

        list.run()

        compare(list.note, "Zusammengelegt.")
    }
}
