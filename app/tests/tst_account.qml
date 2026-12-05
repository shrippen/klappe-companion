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
        Vfx.account = { url: "", user: "", certificates: "roots" }
        Vfx.debugBuild = false
        Vfx.checkedPassword = ""
        Vfx.klappeFolder = ""
        Vfx.linkRefused = false
        Vfx.syncing = false
        Vfx.syncedPassword = ""
        Vfx.syncAnswer = JSON.stringify({
            key: "", report: { devices: 1, refused: [], klappe: "", upload: true }
        })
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
        tryVerify(() => win.pages.items["vfx/FieldPage"] !== undefined && !win.pages.cool.running, 15000)
    }

    function openPage() {
        win.pageStack.push(Qt.resolvedUrl("../qml/vfx/AccountPage.qml"), {})
        tryCompare(win.pageStack, "depth", 2, 2000)
        const page = win.pageStack.currentItem
        page.reload()
        return page
    }


    // The certificate switch of debug builds, or null.
    function certificateSwitch(item) {
        if (item.toggled !== undefined && item.checkable === true) {
            return item
        }
        for (let i = 0; i < item.children.length; i++) {
            const found = certificateSwitch(item.children[i])
            if (found) {
                return found
            }
        }
        return null
    }

    function test_release_build_offers_no_certificate_switch() {
        const page = openPage()

        verify(!certificateSwitch(page).visible)
    }

    function test_debug_build_turns_the_certificate_check_off() {
        Vfx.debugBuild = true
        const page = openPage()
        const toggle = certificateSwitch(page)
        verify(toggle.visible)

        toggle.toggle()
        toggle.toggled()

        compare(Vfx.account.certificates, "off")
        tryVerify(() => certificateSwitch(page).checked, 2000)
    }

    function test_switch_shows_the_saved_check() {
        Vfx.debugBuild = true
        Vfx.account = { url: "", user: "", certificates: "off" }
        const page = openPage()

        verify(certificateSwitch(page).checked)
    }

    function test_typed_password_goes_through_the_keystore() {
        const page = openPage()
        const fields = []
        collect(page, fields)
        compare(fields.length, 4)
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

    function test_sync_links_the_folder_and_takes_the_kept_password() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = " Filme/Wartburg.klappe "

        page.sync()

        compare(Vfx.klappeFolder, "Filme/Wartburg.klappe")
        compare(Vfx.syncedPassword, "alt")
        compare(Vfx.checkedPassword, "", "a sync is no check")
        compare(page.synced, "ok")
        compare(page.syncText(), "ui.klappe.synced")
        compare(fields[3].text, "Filme/Wartburg.klappe")
    }

    function test_sync_names_refused_files_and_the_klappe_project() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Vfx.syncAnswer = JSON.stringify({ key: "", report: {
            devices: 0, refused: ["0000beef.yaml"], klappe: "ui.error.klappe_newer", upload: true
        } })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        // The double's texts are their keys, without the place for the names.
        compare(page.syncText().split("\n"),
                ["ui.klappe.synced", "ui.error.klappe_newer", "ui.klappe.refused"])
    }

    function test_sync_that_went_up_with_a_warning_is_not_shown_as_good() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Vfx.syncAnswer = JSON.stringify({ key: "", report: {
            devices: 0, refused: [], klappe: "ui.error.klappe_newer", upload: true, partly: true
        } })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(page.syncTone(), "partly")
    }

    function test_failed_sync_shows_its_text() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Vfx.syncAnswer = JSON.stringify({ key: "ui.error.network", report: null })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(page.synced, "ui.error.network")
        compare(page.syncText(), "ui.error.network")
    }

    function test_sync_without_kept_password_is_named() {
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(Vfx.syncedPassword, "")
        compare(page.synced, "ui.account.no_password")
        compare(page.result, "", "the check's answer stays untouched")
    }

    function test_no_check_while_a_sync_runs() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Vfx.syncAnswer = ""
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"
        page.sync()
        compare(page.synced, "syncing")

        page.check()
        page.sync()

        compare(Vfx.checkedPassword, "", "no check while the sync runs")
        compare(page.synced, "syncing")
        compare(page.action, "sync")
    }

    function test_sync_leaves_the_checks_answer() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        page.check()
        compare(page.result, "ok")
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(page.synced, "ok")
        compare(page.result, "ok")
    }

    function test_check_keeps_a_typed_folder() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.check()

        compare(fields[3].text, "Filme/Wartburg.klappe")
    }

    function test_sync_running_from_an_earlier_page_blocks_a_new_one() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Vfx.syncing = true
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(Vfx.syncedPassword, "")
        compare(page.syncText(), "ui.klappe.syncing")
    }

    function test_failed_upload_still_shows_what_was_read() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Vfx.syncAnswer = JSON.stringify({ key: "ui.error.network", report: {
            devices: 2, refused: [], klappe: "", upload: true
        } })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(page.syncText().split("\n"), ["ui.error.network", "ui.klappe.synced"])
    }

    function test_changed_account_drops_the_old_checks_answer() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        page.check()
        compare(page.result, "ok")
        const fields = []
        collect(page, fields)
        fields[0].text = "https://cloud.b.example/dav/"
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(page.result, "", "account B was never checked")
    }

    function test_changed_account_with_refused_link_drops_the_checks_answer() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        page.check()
        compare(page.result, "ok")
        const fields = []
        collect(page, fields)
        fields[0].text = "https://cloud.b.example/dav/"
        fields[3].text = "Filme/Wartburg.klappe"
        Vfx.linkRefused = true

        page.sync()

        compare(page.result, "", "account B was saved but never checked")
    }

    function test_own_file_left_alone_says_this_devices_data_did_not_go_up() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Vfx.syncAnswer = JSON.stringify({ key: "ui.error.klappe_not_uploaded", report: {
            devices: 1, refused: ["0000beef.yaml"], klappe: "", upload: false
        } })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(page.synced, "ui.error.klappe_not_uploaded")
        compare(page.syncText().split("\n"),
                ["ui.error.klappe_not_uploaded", "ui.klappe.synced", "ui.klappe.refused"])
    }

    function test_sync_failing_before_it_ran_drops_the_last_report() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Vfx.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"
        page.sync()
        verify(page.report !== null)
        fields[0].text = "http://kein-https.example/"

        page.sync()

        compare(page.report, null)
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
