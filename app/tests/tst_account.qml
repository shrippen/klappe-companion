import QtQuick
import QtTest
import Companion.Bridge
import Companion.Platform

// The account page: a typed password goes to the keystore and from there to the check, never
// into the session's saved account; an empty field uses the kept one.
TestCase {
    name: "Account"
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function init() {
        Platform.secrets = {}
        Vfx.account = { url: "", user: "" }
        Vfx.checkedPassword = ""
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
    }

    function cleanup() {
        // PageCache has finished its async preload; torn down earlier it calls into a dead window.
        // The last page made starts `cool` at once, so "made and cooled" is the end, also on a
        // busy machine where the short `cool.running` could be missed.
        tryVerify(() => win.pages.items["FieldPage"] !== undefined && !win.pages.cool.running, 15000)
    }

    function openPage() {
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/AccountPage.qml"), {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        page.reload()
        return page
    }


    function test_typed_password_goes_through_the_keystore() {
        const page = openPage()
        const fields = []
        collect(page, fields)
        compare(fields.length, 3)
        fields[0].text = "https://cloud.example/dav/"
        fields[1].text = "anna"
        fields[2].text = "geheim"

        page.check()

        compare(Platform.secrets["webdav anna https://cloud.example/dav/"], "geheim")
        compare(Vfx.account.url, "https://cloud.example/dav/")
        compare(Vfx.account.password, undefined)
        compare(Vfx.checkedPassword, "geheim")
        compare(Vfx.checkedCertificates, "PEM")
        compare(fields[2].text, "")
        compare(page.result, "ok")
    }

    function test_empty_field_uses_the_kept_password() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()

        page.check()

        compare(Vfx.checkedPassword, "alt")
        compare(page.result, "ok")
    }

    function test_changed_address_needs_the_password_again() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[0].text = "https://cloud.b.example/dav/"

        page.check()

        compare(Vfx.checkedPassword, "")
        compare(page.result, "ui.account.no_password")
    }

    function test_changed_user_needs_the_password_again() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[1].text = "ben"

        page.check()

        compare(Vfx.checkedPassword, "")
        compare(page.result, "ui.account.no_password")
    }

    function test_no_kept_password_is_named() {
        const page = openPage()

        page.check()

        compare(Vfx.checkedPassword, "")
        compare(page.result, "ui.account.no_password")
    }

    // The text fields below `item`, in the order shown.
    function collect(item, out) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            if (child.echoMode !== undefined && child.placeholderText !== undefined) {
                out.push(child)
            }
            collect(child, out)
        }
    }
}
