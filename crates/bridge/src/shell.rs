//! The `Shell` QML object: declaration only. The calls are in `shell/`, one file per area.
//! What belongs to the app and not to a module: opening the data, texts and language,
//! preferences, the WebDAV account, the link to a Klappe project and the sync, the projects,
//! the trash, the safety copy and the import.

// cxx-qt generates the FFI; the bridge has no hand-written unsafe code.
#![allow(unsafe_code)]

mod account;
mod copy;
mod klappe;
mod login;
mod prefs;
mod project;
mod report;
mod start;
mod trash;

use cxx_qt_lib::QString;

/// Backing data of `Shell`.
#[derive(Debug, Default)]
pub struct ShellRust {
    ready: bool,
    error: QString,
    detail: QString,
    revision: i32,
    syncing: bool,
    language: QString,
}

#[cxx_qt::bridge]
pub(crate) mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    // The account check and the sync answer from their own threads (`shell/account.rs`,
    // `shell/klappe.rs`).
    impl cxx_qt::Threading for Shell {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        /// The session is open.
        #[qproperty(bool, ready)]
        /// Catalogue key (`ui.error.*`) of the last failed command of `Shell`, empty after a
        /// command that worked.
        #[qproperty(QString, error)]
        /// English detail of the last failure, for the log.
        #[qproperty(QString, detail)]
        /// Counts every successful command or patch, of `Shell` and (`Vfx.changed`) of the
        /// modules; pages read their view again.
        #[qproperty(i32, revision)]
        /// A sync with Klappe is running; another one waits until it ended (`shell/klappe.rs`).
        #[qproperty(bool, syncing)]
        /// The language of the texts, `de` or `en`, as the session decided it; empty before
        /// `open`. Pages read it through `Texts.language`.
        #[qproperty(QString, language, READ, NOTIFY)]
        type Shell = super::ShellRust;

        /// A command failed; its `ui.error.*` key. Sent for every failure, also the same
        /// one twice in a row (the property `error` then does not change).
        #[qsignal]
        fn failed(self: Pin<&mut Shell>, key: QString);

        /// A project was deleted and can be taken back: what `restore` takes. The page shows
        /// "Rückgängig" for a few seconds.
        #[qsignal]
        fn removed(
            self: Pin<&mut Shell>,
            project_id: QString,
            kind: QString,
            key: QString,
            kind_text: QString,
        );

        /// `device_lang`: the device's language, two letters (`Platform.language`).
        #[qinvokable]
        fn open(
            self: Pin<&mut Shell>,
            data_dir: &QString,
            outbox_dir: &QString,
            device_lang: &QString,
        ) -> bool;

        /// A module changed the data (`Vfx.changed`): counts `revision`, follows the language.
        #[qinvokable]
        fn bump(self: Pin<&mut Shell>);

        /// The text for `key` in `language`; an unknown key returns the key. Pages call
        /// `Texts.t`, which makes a binding follow the language.
        #[qinvokable]
        fn text(self: &Shell, key: &QString) -> QString;

        /// A number as the pages show it (decimal sign of the language), as JSON text.
        #[qinvokable]
        #[cxx_name = "numberText"]
        fn number_text(self: Pin<&mut Shell>, number: f64) -> QString;

        #[qinvokable]
        #[cxx_name = "prefsView"]
        fn prefs_view(self: Pin<&mut Shell>) -> QString;
        /// The languages to choose from as JSON `[{value, text}]`, each by its own name.
        #[qinvokable]
        #[cxx_name = "languagesView"]
        fn languages_view(self: Pin<&mut Shell>) -> QString;
        #[qinvokable]
        #[cxx_name = "setPrefs"]
        fn set_prefs(self: Pin<&mut Shell>, theme: &QString, language: &QString) -> bool;
        /// The module used last (`prefsView`'s `module`). Nothing reads again.
        #[qinvokable]
        #[cxx_name = "noteModule"]
        fn note_module(self: Pin<&mut Shell>, id: &QString);

        /// The name of this device as JSON text (LF-78); the sync takes it to the others.
        #[qinvokable]
        #[cxx_name = "deviceName"]
        fn device_name(self: Pin<&mut Shell>) -> QString;
        #[qinvokable]
        #[cxx_name = "setDeviceName"]
        fn set_device_name(self: Pin<&mut Shell>, name: &QString) -> bool;

        // The WebDAV account (LF-70). The password and the certificates (PEM) come from the
        // platform through the page; neither is kept.
        #[qinvokable]
        #[cxx_name = "accountView"]
        fn account_view(self: Pin<&mut Shell>) -> QString;
        /// The keystore name of the password when a sync is due at start; empty for none.
        #[qinvokable]
        #[cxx_name = "startSyncKey"]
        fn start_sync_key(self: Pin<&mut Shell>) -> QString;
        /// The keystore names of the passwords of projects that left the phone, as a JSON
        /// list; the shell deletes them and tells with `secretGone`.
        #[qinvokable]
        #[cxx_name = "goneSecrets"]
        fn gone_secrets(self: Pin<&mut Shell>) -> QString;
        #[qinvokable]
        #[cxx_name = "secretGone"]
        fn secret_gone(self: Pin<&mut Shell>, key: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setAccount"]
        fn set_account(self: Pin<&mut Shell>, url: &QString, user: &QString) -> bool;
        /// `roots` checks the server's certificate, `off` (debug builds only) does not.
        #[qinvokable]
        #[cxx_name = "setCertificates"]
        fn set_certificates(self: Pin<&mut Shell>, check: &QString) -> bool;
        /// Takes over the account of another project (`project` is its id).
        #[qinvokable]
        #[cxx_name = "adoptAccount"]
        fn adopt_account(self: Pin<&mut Shell>, project: &QString) -> bool;
        /// Removes the account of the project shown; the page deletes its password.
        #[qinvokable]
        #[cxx_name = "clearAccount"]
        fn clear_account(self: Pin<&mut Shell>) -> bool;
        /// Logs in beside the pages; `accountChecked` brings the answer.
        #[qinvokable]
        #[cxx_name = "checkAccount"]
        fn check_account(self: Pin<&mut Shell>, password: &QString, certificates: &QString);

        /// The check of the account ended: the key of the failure's text, empty when the
        /// server took the login.
        #[qsignal]
        #[cxx_name = "accountChecked"]
        fn account_checked(self: Pin<&mut Shell>, key: QString);

        /// Lists the subfolders of `path` in the account beside the pages; `foldersListed`
        /// brings the answer.
        #[qinvokable]
        #[cxx_name = "listFolders"]
        fn list_folders(
            self: Pin<&mut Shell>,
            password: &QString,
            certificates: &QString,
            path: &QString,
        );

        /// The listing ended: JSON `{key, path, folders: [{name, path, project}]}`; `key` is
        /// empty when it worked, else the key of the failure's text.
        #[qsignal]
        #[cxx_name = "foldersListed"]
        fn folders_listed(self: Pin<&mut Shell>, answer: QString);

        /// Begins Nextcloud's browser login at `server` (`cloud.example`) beside the pages,
        /// with the platform's certificates (PEM). Cancels one that runs.
        #[qinvokable]
        #[cxx_name = "startNextcloudLogin"]
        fn start_nextcloud_login(self: Pin<&mut Shell>, server: &QString, certificates: &QString);
        /// Stops waiting for the login; its answer, if one comes, is dropped.
        #[qinvokable]
        #[cxx_name = "cancelNextcloudLogin"]
        fn cancel_nextcloud_login(self: Pin<&mut Shell>);

        /// The page the person confirms the access on, always `https://`.
        #[qsignal]
        #[cxx_name = "nextcloudLoginPage"]
        fn nextcloud_login_page(self: Pin<&mut Shell>, url: QString);
        /// Access was granted: the login's card saves address and user (`setAccount`), its page
        /// puts the app password in the keystore and forgets it. Nothing is saved before.
        #[qsignal]
        #[cxx_name = "nextcloudLoginGranted"]
        fn nextcloud_login_granted(
            self: Pin<&mut Shell>,
            url: QString,
            user: QString,
            password: QString,
        );
        /// The login ended without a grant: the key of the failure's text.
        #[qsignal]
        #[cxx_name = "nextcloudLoginFailed"]
        fn nextcloud_login_failed(self: Pin<&mut Shell>, key: QString);

        // The link to a Klappe project and the sync with it (E-19 to E-23).
        #[qinvokable]
        #[cxx_name = "linkKlappe"]
        fn link_klappe(self: Pin<&mut Shell>, folder: &QString) -> bool;
        /// `{folder, shots}` of the project shown; `folder` empty without a link.
        #[qinvokable]
        #[cxx_name = "klappeView"]
        fn klappe_view(self: Pin<&mut Shell>) -> QString;
        /// `{linked, last, waiting}` of the project shown (LF-75): `last` the time of the last
        /// upload, empty before the first; `waiting` when an edit is not yet uploaded.
        #[qinvokable]
        #[cxx_name = "syncStatus"]
        fn sync_status(self: Pin<&mut Shell>) -> QString;
        /// Syncs beside the pages; `klappeSynced` brings the answer.
        #[qinvokable]
        #[cxx_name = "syncKlappe"]
        fn sync_klappe(self: Pin<&mut Shell>, password: &QString, certificates: &QString);

        /// The sync ended: JSON `{key, report}`, `key` the failure's text (empty for none),
        /// `report` what it found (`null` when it failed before taking anything).
        #[qsignal]
        #[cxx_name = "klappeSynced"]
        fn klappe_synced(self: Pin<&mut Shell>, answer: QString);

        // The projects: views are JSON, empty on failure.
        #[qinvokable]
        #[cxx_name = "homeView"]
        fn home_view(self: Pin<&mut Shell>) -> QString;
        /// `{"id", "existing"}`: `existing` when the name is taken, nothing was made.
        #[qinvokable]
        /// `from`: the project whose settings it takes as a copy, empty for none.
        #[cxx_name = "addProject"]
        fn add_project(self: Pin<&mut Shell>, name: &QString, from: &QString) -> QString;
        /// `{id, existing}` as `addProject`: nothing renamed when `existing`.
        #[qinvokable]
        #[cxx_name = "renameProject"]
        fn rename_project(self: Pin<&mut Shell>, project_id: &QString, name: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "openProject"]
        fn open_project(self: Pin<&mut Shell>, project_id: &QString) -> bool;
        /// "Kein Projekt": no project open for any module.
        #[qinvokable]
        #[cxx_name = "closeProject"]
        fn close_project(self: Pin<&mut Shell>) -> bool;
        #[qinvokable]
        #[cxx_name = "openDay"]
        fn open_day(self: Pin<&mut Shell>, project_id: &QString, day_id: &QString) -> bool;
        /// Joining (LF-05): the pairs of one name that can be joined, JSON.
        #[qinvokable]
        #[cxx_name = "joinOffers"]
        fn join_offers(self: Pin<&mut Shell>) -> QString;
        #[qinvokable]
        #[cxx_name = "joinProjects"]
        fn join_projects(self: Pin<&mut Shell>, older: &QString, younger: &QString) -> QString;

        // The trash (LF-63).
        #[qinvokable]
        #[cxx_name = "removeProject"]
        fn remove_project(self: Pin<&mut Shell>, project_id: &QString) -> bool;
        #[qinvokable]
        fn restore(
            self: Pin<&mut Shell>,
            project_id: &QString,
            kind: &QString,
            key: &QString,
        ) -> bool;
        #[qinvokable]
        #[cxx_name = "trashView"]
        fn trash_view(self: Pin<&mut Shell>) -> QString;

        // The safety copy and the import: files lie in the outbox, the platform moves them.
        #[qinvokable]
        fn backup(self: Pin<&mut Shell>) -> QString;
        /// What a backup holds and lacks as JSON `{has, without: [...]}`, ready to show.
        #[qinvokable]
        #[cxx_name = "backupContents"]
        fn backup_contents(self: Pin<&mut Shell>) -> QString;
        /// Whether the picked file is a backup; if not, the error is reported and nothing changed.
        #[qinvokable]
        #[cxx_name = "checkBackup"]
        fn check_backup(self: Pin<&mut Shell>, file_name: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "importFile"]
        fn import_file(self: Pin<&mut Shell>, file_name: &QString, mode: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "mergeCopy"]
        fn merge_copy(self: Pin<&mut Shell>, name: &QString) -> QString;
    }
}
