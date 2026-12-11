import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import Companion.Platform
import "data.js" as Data

// Picks the folder of the Klappe project on the server: the subfolders of the current folder,
// "up", and a tap on a project (`<name>.klappe`, as the session says) hands its path back; a
// folder that is a project itself (it holds `projekt.toml`) is picked as it is. Only a project
// can be picked: the app never makes one (E-20). The
// password comes from the keystore for each listing and is never kept.
//
//   open(path) ─► Platform.readSecret ─► Shell.listFolders(secret, certificates, path)
//   ◄─ Shell.foldersListed({key, path, folders})      project tapped ─► choose(path), back
ShellPage {
    id: page

    // The keystore entry of the account's password (`Shell.accountView().secret_key`).
    property string secretKey: ""
    // Called with the path of the project that was picked.
    property var choose: null
    // The folder shown, relative to the account; empty is the root.
    property string path: ""
    property var folders: []
    // The folder shown is a Klappe project itself.
    property bool here: false
    // "loading", "ok", or the key of a failure.
    property string state_: "loading"
    // A password was asked of the keystore and has not come yet.
    property bool waiting: false

    title: Texts.t("ui.folder.title")

    onReload: {
        if (page.state_ === "loading" && !page.waiting) {
            page.open(page.path)
        }
    }

    function open(path) {
        page.path = path
        page.folders = []
        page.here = false
        page.state_ = "loading"
        page.waiting = true
        secret.fetch(page.secretKey)
    }

    function parentOf(path) {
        const cut = path.lastIndexOf("/")
        return cut < 0 ? "" : path.substring(0, cut)
    }

    function tap(folder) {
        if (!folder.project) {
            page.open(folder.path)
            return
        }
        page.pick(folder.path)
    }

    // The key of the line under the listing.
    function hint() {
        if (page.here) {
            return page.path === "" ? "ui.folder.root_project" : "ui.folder.is_project"
        }
        return page.folders.some(f => f.project) ? "ui.folder.pick_hint" : "ui.folder.no_project"
    }

    function pick(path) {
        if (page.choose) {
            page.choose(path)
        }
        page.leave()
    }

    Secret {
        id: secret

        onGot: (password, key) => {
            page.waiting = false
            // Another account since the read: its password is not this one's.
            if (key !== (Data.parse(Shell.accountView())?.secret_key ?? key)) {
                return
            }
            Shell.listFolders(password, Platform.certificates(), page.path)
        }
        onFailed: key => {
            page.waiting = false
            page.state_ = key
        }
    }

    Connections {
        target: Shell

        function onFoldersListed(answer) {
            const parsed = Data.parse(answer)
            // An answer for a folder left meanwhile is not shown.
            if (parsed === null || parsed.path !== page.path) {
                return
            }
            page.folders = parsed.folders
            page.here = parsed.project === true
            page.state_ = parsed.key === "" ? "ok" : parsed.key
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(8)

        QQC2.Label {
            Layout.fillWidth: true
            text: Data.fill(Texts.t("ui.folder.here"), ["/" + page.path])
            color: KanteStyle.mutedTextColor
            wrapMode: Text.Wrap
        }
        KanteButton {
            visible: page.path !== ""
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            text: "‹ " + Texts.t("ui.folder.up")
            onClicked: page.open(page.parentOf(page.path))
        }
        QQC2.Label {
            visible: page.state_ === "loading"
            Layout.fillWidth: true
            text: Texts.t("ui.folder.loading")
            color: KanteStyle.mutedTextColor
        }
        QQC2.Label {
            visible: page.state_ !== "loading" && page.state_ !== "ok"
            Layout.fillWidth: true
            text: Texts.t(page.state_)
            color: KanteStyle.negativeTextColor
            wrapMode: Text.Wrap
        }
        QQC2.Label {
            visible: page.state_ === "ok" && page.folders.length === 0
            Layout.fillWidth: true
            text: Texts.t("ui.folder.none")
            color: KanteStyle.mutedTextColor
        }
        // Only a Klappe project can be picked, by a tap: the page says so, and when a folder
        // holds none (owner, 11.12.2026).
        QQC2.Label {
            visible: page.state_ === "ok"
            Layout.fillWidth: true
            text: Texts.t(page.hint())
            color: KanteStyle.mutedTextColor
            wrapMode: Text.Wrap
        }
        // The root cannot be linked: a link names a folder. Made only when shown, so the page's
        // first push stays small (tst_page_budget).
        Loader {
            active: page.state_ === "ok" && page.here && page.path !== ""
            visible: active
            Layout.fillWidth: true

            sourceComponent: KanteButton {
                size: KanteButton.Size.Large
                emphasis: KanteButton.Emphasis.Primary
                text: Texts.t("ui.folder.pick_here")
                onClicked: page.pick(page.path)
            }
        }
        Repeater {
            model: page.folders

            KanteButton {
                required property var modelData

                Layout.fillWidth: true
                size: KanteButton.Size.Large
                emphasis: modelData.project ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                text: modelData.project ? modelData.name : modelData.name + " ›"
                onClicked: page.tap(modelData)
            }
        }
    }
}
