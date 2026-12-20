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
    // The links the page asked to open.
    property var opened: []

    function init() {
        Platform.secrets = {}
        Shell.account = { url: "", user: "", certificates: "roots" }
        Shell.debugBuild = false
        Shell.checkedPassword = ""
        Shell.loginServer = ""
        Shell.loginCertificates = ""
        Shell.loginsCancelled = 0
        Shell.klappeFolder = ""
        Shell.linkRefused = false
        Shell.syncing = false
        Shell.syncedPassword = ""
        Shell.syncAnswer = JSON.stringify({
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
        tryVerify(() => win.pages.settled, 15000)
    }

    function openPage() {
        win.pageStack.push(Qt.resolvedUrl("../qml/shell/AccountPage.qml"), {})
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
        Shell.debugBuild = true
        const page = openPage()
        const toggle = certificateSwitch(page)
        verify(toggle.visible)

        toggle.toggle()
        toggle.toggled()

        compare(Shell.account.certificates, "off")
        tryVerify(() => certificateSwitch(page).checked, 2000)
    }

    function test_switch_shows_the_saved_check() {
        Shell.debugBuild = true
        Shell.account = { url: "", user: "", certificates: "off" }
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
        compare(Shell.account.url, "https://cloud.example/dav/")
        compare(Shell.account.password, undefined)
        compare(Shell.checkedPassword, "geheim")
        compare(Shell.checkedCertificates, "PEM")
        compare(fields[2].text, "")
        compare(page.result, "ok")
    }

    function test_empty_field_uses_the_kept_password() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()

        page.check()

        compare(Shell.checkedPassword, "alt")
        compare(page.result, "ok")
    }

    // A read dropped for another account leaves no "checking" and no locked buttons.
    function test_a_dropped_password_unlocks_the_page() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        Platform.slow = true
        Platform.pending = []

        page.check()
        compare(page.result, "checking")
        Shell.account = { url: "https://cloud.b.example/dav/", user: "anna" }
        Platform.slow = false
        Platform.answer()

        compare(page.result, "")
        compare(page.busy, false)
        compare(Shell.checkedPassword, "")
    }

    function test_changed_address_needs_the_password_again() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[0].text = "https://cloud.b.example/dav/"

        page.check()

        compare(Shell.checkedPassword, "")
        compare(page.result, "ui.account.no_password")
    }

    function test_changed_user_needs_the_password_again() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[1].text = "ben"

        page.check()

        compare(Shell.checkedPassword, "")
        compare(page.result, "ui.account.no_password")
    }

    function test_no_kept_password_is_named() {
        const page = openPage()

        page.check()

        compare(Shell.checkedPassword, "")
        compare(page.result, "ui.account.no_password")
    }

    function test_sync_links_the_folder_and_takes_the_kept_password() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = " Filme/Wartburg.klappe "

        page.sync()

        compare(Shell.klappeFolder, "Filme/Wartburg.klappe")
        compare(Shell.syncedPassword, "alt")
        compare(Shell.checkedPassword, "", "a sync is no check")
        compare(klappe(page).synced, "ok")
        compare(klappe(page).syncText(), "ui.klappe.synced")
        compare(fields[3].text, "Filme/Wartburg.klappe")
    }

    function test_sync_names_refused_files_and_the_klappe_project() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Shell.syncAnswer = JSON.stringify({ key: "", report: {
            devices: 0, refused: ["0000beef.yaml"], klappe: "ui.error.klappe_newer", upload: true
        } })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        // The double's texts are their keys, without the place for the names.
        compare(klappe(page).syncText().split("\n"),
                ["ui.klappe.synced", "ui.error.klappe_newer", "ui.klappe.refused"])
    }

    function test_sync_that_went_up_with_a_warning_is_not_shown_as_good() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Shell.syncAnswer = JSON.stringify({ key: "", report: {
            devices: 0, refused: [], klappe: "ui.error.klappe_newer", upload: true, partly: true
        } })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(klappe(page).syncTone(), "partly")
    }

    function test_failed_sync_shows_its_text() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Shell.syncAnswer = JSON.stringify({ key: "ui.error.network", report: null })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(klappe(page).synced, "ui.error.network")
        compare(klappe(page).syncText(), "ui.error.network")
    }

    function test_sync_without_kept_password_is_named() {
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(Shell.syncedPassword, "")
        compare(klappe(page).synced, "ui.account.no_password")
        compare(page.result, "", "the check's answer stays untouched")
    }

    function test_no_check_while_a_sync_runs() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Shell.syncAnswer = ""
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"
        page.sync()
        compare(klappe(page).synced, "syncing")

        page.check()
        page.sync()

        compare(Shell.checkedPassword, "", "no check while the sync runs")
        compare(klappe(page).synced, "syncing")
        compare(page.action, "sync")
    }

    function test_sync_leaves_the_checks_answer() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        page.check()
        compare(page.result, "ok")
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(klappe(page).synced, "ok")
        compare(page.result, "ok")
    }

    // Review of #156: a sync that brought data or photos makes the pages read again; what was
    // being typed meanwhile was gone without a word.
    function test_a_reread_keeps_what_is_being_typed() {
        const page = openPage()
        const fields = ["address", "user", "password"].map(n => findChild(page, n))
        fields.forEach(f => f.text = f.objectName + " typed")

        page.reload()

        fields.forEach(f => compare(f.text, f.objectName + " typed"))
    }

    function test_a_changed_account_is_shown() {
        const page = openPage()
        findChild(page, "password").text = "typed"

        Shell.account = { url: "https://other.example", user: "lea", certificates: "roots" }
        page.reload()

        compare(findChild(page, "address").text, "https://other.example")
        compare(findChild(page, "user").text, "lea")
        compare(findChild(page, "password").text, "")
    }

    function test_check_keeps_a_typed_folder() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.check()

        compare(fields[3].text, "Filme/Wartburg.klappe")
    }

    function test_sync_running_from_an_earlier_page_blocks_a_new_one() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Shell.syncing = true
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(Shell.syncedPassword, "")
        compare(klappe(page).syncText(), "ui.klappe.syncing")
    }

    function test_failed_upload_still_shows_what_was_read() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Shell.syncAnswer = JSON.stringify({ key: "ui.error.network", report: {
            devices: 2, refused: [], klappe: "", upload: true
        } })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(klappe(page).syncText().split("\n"), ["ui.error.network", "ui.klappe.synced"])
    }

    function test_changed_account_drops_the_old_checks_answer() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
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
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        page.check()
        compare(page.result, "ok")
        const fields = []
        collect(page, fields)
        fields[0].text = "https://cloud.b.example/dav/"
        fields[3].text = "Filme/Wartburg.klappe"
        Shell.linkRefused = true

        page.sync()

        compare(page.result, "", "account B was saved but never checked")
    }

    function test_own_file_left_alone_says_this_devices_data_did_not_go_up() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        Shell.syncAnswer = JSON.stringify({ key: "ui.error.klappe_not_uploaded", report: {
            devices: 1, refused: ["0000beef.yaml"], klappe: "", upload: false
        } })
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"

        page.sync()

        compare(klappe(page).synced, "ui.error.klappe_not_uploaded")
        compare(klappe(page).syncText().split("\n"),
                ["ui.error.klappe_not_uploaded", "ui.klappe.synced", "ui.klappe.refused"])
    }

    function test_sync_failing_before_it_ran_drops_the_last_report() {
        Platform.secrets = { "webdav anna https://cloud.a.example/dav/": "alt" }
        Shell.account = { url: "https://cloud.a.example/dav/", user: "anna" }
        const page = openPage()
        const fields = []
        collect(page, fields)
        fields[3].text = "Filme/Wartburg.klappe"
        page.sync()
        verify(klappe(page).report !== null)
        fields[0].text = "http://kein-https.example/"

        page.sync()

        compare(klappe(page).report, null)
    }

    // The child of `item` named `name`.
    function named(item, name) {
        for (let i = 0; i < item.children.length; i++) {
            if (item.children[i].objectName === name) {
                return item.children[i]
            }
            const found = named(item.children[i], name)
            if (found) {
                return found
            }
        }
        return null
    }

    function login(page) {
        return findChild(page, "nextcloudLogin")
    }

    function klappe(page) {
        return findChild(page, "klappeSync")
    }

    function serverField(page) {
        return named(page, "nextcloudServer")
    }

    // A login in progress: the page waits and holds the replaceable opener's calls.
    function startLogin(page) {
        opened = []
        login(page).openLink = url => { opened.push(url) }
        serverField(page).text = " cloud.example "
        login(page).start()
    }

    function test_nextcloud_login_waits_and_opens_the_https_page() {
        const page = openPage()
        startLogin(page)

        compare(login(page).status, "waiting")
        compare(Shell.loginServer, "cloud.example")
        compare(Shell.loginCertificates, "PEM")
        verify(page.busy, "no check or second login meanwhile")

        Shell.nextcloudLoginPage("https://cloud.example/login/flow/abc")

        compare(login(page).link, "https://cloud.example/login/flow/abc")
        compare(opened, ["https://cloud.example/login/flow/abc"])
    }

    function test_nextcloud_login_never_opens_another_scheme() {
        const page = openPage()
        startLogin(page)

        Shell.nextcloudLoginPage("file:///etc/passwd")
        Shell.nextcloudLoginPage("javascript:alert(1)")
        Shell.nextcloudLoginPage("http://cloud.example/login")

        compare(opened, [])
    }

    function test_nextcloud_grant_goes_to_the_keystore_and_is_checked_once() {
        const page = openPage()
        startLogin(page)

        Shell.nextcloudLoginGranted("https://cloud.example/remote.php/dav/files/anna/", "anna",
                                    "app-pass-word")
        compare(Shell.account.url, "https://cloud.example/remote.php/dav/files/anna/")

        compare(Platform.secrets["webdav anna https://cloud.example/remote.php/dav/files/anna/"],
                "app-pass-word")
        compare(Shell.checkedPassword, "app-pass-word")
        compare(page.result, "ok")
        compare(login(page).status, "ok")
        compare(page.typed, "", "the page forgets the password")
        const fields = []
        collect(page, fields)
        compare(fields[0].text, "https://cloud.example/remote.php/dav/files/anna/")
        compare(fields[1].text, "anna")
        compare(fields[2].text, "", "the password field stays empty")
    }

    // Review of #156: the same account again, after an old password was typed: left in its field,
    // the next check wrote it over the new app password.
    function test_nextcloud_grant_for_the_same_account_empties_the_fields() {
        const url = "https://cloud.example/remote.php/dav/files/anna/"
        Shell.account = { url: url, user: "anna", certificates: "roots" }
        const page = openPage()
        startLogin(page)
        findChild(page, "address").text = "https://typo.example"
        findChild(page, "password").text = "old"

        Shell.nextcloudLoginGranted(url, "anna", "app-pass-word")

        compare(findChild(page, "address").text, url)
        compare(findChild(page, "password").text, "")
    }

    function test_nextcloud_grant_after_a_cancel_is_ignored() {
        const page = openPage()
        startLogin(page)

        login(page).cancel()
        Shell.nextcloudLoginGranted("https://cloud.example/dav/", "anna", "app-pass-word")

        compare(Platform.secrets, {})
        compare(Shell.checkedPassword, "")
        compare(login(page).status, "")
    }

    function test_leaving_the_page_while_waiting_cancels_the_login() {
        const page = openPage()
        startLogin(page)

        win.pageStack.pop()

        tryCompare(Shell, "loginsCancelled", 1, 2000)
    }

    function test_leaving_the_page_without_a_login_cancels_nothing() {
        const page = openPage()

        win.pageStack.pop()
        wait(100)

        compare(Shell.loginsCancelled, 0)
    }

    function test_a_grant_without_a_page_saves_nothing() {
        const page = openPage()
        startLogin(page)
        win.pageStack.pop()
        tryCompare(Shell, "loginsCancelled", 1, 2000)

        Shell.nextcloudLoginGranted("https://cloud.example/dav/", "anna", "app-pass-word")

        compare(Shell.account.url, "", "the account stays as it was")
        compare(Platform.secrets, {})
    }

    function test_a_refused_address_in_a_grant_is_shown_and_keeps_the_account() {
        const page = openPage()
        startLogin(page)

        Shell.nextcloudLoginGranted("http://cloud.example/dav/", "anna", "app-pass-word")

        compare(login(page).status, "ui.error.account_address")
        compare(Platform.secrets, {})
        compare(Shell.checkedPassword, "")
    }

    function test_cancel_calls_the_bridge() {
        const page = openPage()
        startLogin(page)

        login(page).cancel()

        compare(Shell.loginsCancelled, 1)
        compare(login(page).status, "")
        verify(!page.busy)
    }

    function test_failed_nextcloud_login_names_its_text() {
        const page = openPage()
        startLogin(page)

        Shell.nextcloudLoginFailed("ui.error.network")

        compare(login(page).status, "ui.error.network")
        verify(!page.busy)
    }

    function test_second_nextcloud_login_waits_for_the_first() {
        const page = openPage()
        startLogin(page)
        Shell.loginServer = ""

        login(page).start()

        compare(Shell.loginServer, "", "one login at a time")
    }

    // The text fields below `item`, in the order shown.
    function collect(item, out) {
        for (let i = 0; i < item.children.length; i++) {
            const child = item.children[i]
            // The fields of the Nextcloud card come first and are found by name.
            if (child.echoMode !== undefined && child.placeholderText !== undefined
                && !child.objectName.startsWith("nextcloud")) {
                out.push(child)
            }
            collect(child, out)
        }
    }

    // Handy test: the hint told of a kept password when there was none.
    function passwordField(page) {
        const fields = []
        collect(page, fields)
        return fields[2]
    }

    function test_the_password_hint_is_empty_without_a_kept_password() {
        Shell.account = { url: "https://cloud.example/dav/", user: "ayla", certificates: "roots" }
        const page = openPage()

        wait(100)
        compare(passwordField(page).placeholderText, "", "no password kept")
    }

    function test_the_password_hint_names_a_kept_password() {
        Shell.account = { url: "https://cloud.example/dav/", user: "ayla", certificates: "roots" }
        Platform.secrets["webdav ayla https://cloud.example/dav/"] = "geheim"
        const page = openPage()

        tryCompare(passwordField(page), "placeholderText", "ui.account.password_kept")
    }

    // QA Q4-09: the answer stood below the visible part of the page.
    function test_the_checks_answer_is_in_sight() {
        Shell.account = { url: "https://cloud.example/dav/", user: "ayla", certificates: "roots" }
        win.height = 480
        const page = openPage()
        page.flickable.contentY = 0

        page.result = "ui.error.server"

        // The label's place is known only once the page is laid out.
        wait(300)
        const label = findChild(page, "accountResult")
        tryVerify(() => {
            const y = label.mapToItem(page.flickable, 0, 0).y
            return y >= 0 && y + label.height <= page.flickable.height
        }, 2000, "in sight")
    }
}
