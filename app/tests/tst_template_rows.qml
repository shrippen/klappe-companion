import QtQuick
import QtTest
import Companion.Bridge

// A template row at phone width shows the whole field name and keeps its switch on screen, also
// when the field is required, carried over and shown only with another field (seen on a Pixel 4:
// "Farbte…", and "Höhe" without a name and its switch cut off).
TestCase {
    name: "TemplateRows"
    width: 393
    height: 800
    when: windowShown

    function field(id, label, shownWith) {
        return { id: id, label: label, enabled: true, required: true, carry: true,
            kind_text: "Zahl", shown_with: shownWith, key_clash: false }
    }

    function cleanup() {
        Vfx.templateViewJson = "null"
    }

    // Every item under `item` for which `wanted` holds, depth first.
    function collect(item, wanted, found) {
        if (wanted(item)) {
            found.push(item)
        }
        for (let i = 0; i < item.children.length; ++i) {
            collect(item.children[i], wanted, found)
        }
        return found
    }

    function test_the_name_and_the_switch_fit_at_phone_width() {
        const fields = [field("kelvin", "Farbtemperatur", ""),
            field("height", "Höhe", "nur mit Stativ")]
        Vfx.templateViewJson = JSON.stringify({ level: "take", title: "Take", fields: fields,
            levels: [{ value: "take", text: "Take" }] })
        const comp = Qt.createComponent("../qml/vfx/TemplatePage.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        const page = createTemporaryObject(comp, this, { width: 393, height: 800 })
        page.reload()
        waitForRendering(page)

        for (const f of fields) {
            const names = collect(page, i => i.text === f.label && i.truncated !== undefined, [])
            compare(names.length, 1, f.label)
            verify(names[0].width > 0, f.label + " has no room")
            verify(!names[0].truncated, f.label + " is cut off")

            // The switch of the same row ends inside the page.
            let row = names[0].parent
            while (row && !row.toString().startsWith("CutButton")) {
                row = row.parent
            }
            verify(row, f.label + " has no row")
            const switches = collect(row, i => i.toggled !== undefined && i.checked !== undefined, [])
            verify(switches.length > 0, f.label + " has no switch")
            const right = switches[0].mapToItem(page, switches[0].width, 0).x
            verify(right <= page.width, f.label + ": switch ends at " + right + " of " + page.width)
        }
    }
}
