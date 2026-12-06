//! The `Vfx` QML object: declaration only. The calls are in `vfx/`, one file per area.

// cxx-qt generates the FFI; the bridge has no hand-written unsafe code.
#![allow(unsafe_code)]

mod account;
mod call;
mod commands;
mod join;
mod klappe;
mod transfer;
mod trash;
mod views;

#[cfg(test)]
mod exposed;

use companion_services::{Catalogue, Session};
use cxx_qt_lib::QString;

/// Backing data of `Vfx`.
#[derive(Debug, Default)]
pub struct VfxRust {
    ready: bool,
    error: QString,
    detail: QString,
    revision: i32,
    syncing: bool,
    language: QString,
    pub(crate) session: Option<Session>,
    /// The texts when the session failed to open: the device's language, no choice to read.
    fallback: Option<Catalogue>,
}

#[cxx_qt::bridge]
pub(crate) mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    // The account check and the sync answer from their own threads (`vfx/account.rs`,
    // `vfx/klappe.rs`).
    impl cxx_qt::Threading for Vfx {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        /// The session is open.
        #[qproperty(bool, ready)]
        /// Catalogue key (`ui.error.*`) of the last failed command, empty after a command that worked.
        #[qproperty(QString, error)]
        /// English detail of the last failure, for the log.
        #[qproperty(QString, detail)]
        /// Counts every successful command or patch; pages read their view again.
        #[qproperty(i32, revision)]
        /// A sync with Klappe is running; another one waits until it ended (`vfx/klappe.rs`).
        #[qproperty(bool, syncing)]
        /// The language of the texts, `de` or `en`, as the session decided it; empty before
        /// `open`. Pages read it through `Texts.language`.
        #[qproperty(QString, language, READ, NOTIFY)]
        type Vfx = super::VfxRust;

        /// A command failed; its `ui.error.*` key. Sent for every failure, also the same
        /// one twice in a row (the property `error` then does not change).
        #[qsignal]
        fn failed(self: Pin<&mut Vfx>, key: QString);

        /// Something was deleted and can be taken back: what `restore` takes. The page shows
        /// "Rückgängig" for a few seconds.
        #[qsignal]
        fn removed(
            self: Pin<&mut Vfx>,
            project_id: QString,
            kind: QString,
            key: QString,
            kind_text: QString,
        );

        /// `device_lang`: the device's language, two letters (`Platform.language`).
        #[qinvokable]
        fn open(
            self: Pin<&mut Vfx>,
            data_dir: &QString,
            outbox_dir: &QString,
            device_lang: &QString,
        ) -> bool;

        /// The text for `key` in `language`; an unknown key returns the key. Pages call
        /// `Texts.t`, which makes a binding follow the language.
        #[qinvokable]
        fn text(self: &Vfx, key: &QString) -> QString;

        // Views: JSON of what a page shows, empty on failure.
        #[qinvokable]
        #[cxx_name = "homeView"]
        fn home_view(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "dayList"]
        fn day_list(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "dayView"]
        fn day_view(self: Pin<&mut Vfx>, day_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "dayFields"]
        fn day_fields(self: Pin<&mut Vfx>, day_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "takeView"]
        fn take_view(self: Pin<&mut Vfx>, take_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "newSetupView"]
        fn new_setup_view(self: Pin<&mut Vfx>, take_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "firstSetupView"]
        fn first_setup_view(self: Pin<&mut Vfx>, day_id: &QString) -> QString;
        /// The row of a field of the new-setup sheet with a value not yet saved (JSON): what
        /// the sheet shows. Empty on failure.
        #[qinvokable]
        #[cxx_name = "setupRow"]
        fn setup_row(
            self: Pin<&mut Vfx>,
            day_id: &QString,
            field: &QString,
            value_json: &QString,
        ) -> QString;
        #[qinvokable]
        #[cxx_name = "dayProposal"]
        fn day_proposal(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "setupProposal"]
        fn setup_proposal(self: Pin<&mut Vfx>, day_id: &QString, picture: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "splatView"]
        fn splat_view(self: Pin<&mut Vfx>, splat_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "openView"]
        fn open_view(self: Pin<&mut Vfx>, day_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "templateView"]
        fn template_view(self: Pin<&mut Vfx>, level: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "fieldView"]
        fn field_view(self: Pin<&mut Vfx>, field_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "lensList"]
        fn lens_list(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "filterList"]
        fn filter_list(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "settingsView"]
        fn settings_view(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "prefsView"]
        fn prefs_view(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "trashView"]
        fn trash_view(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "joinOffers"]
        fn join_offers(self: Pin<&mut Vfx>) -> QString;
        /// A number as the pages show it (decimal sign of the language), as JSON text.
        #[qinvokable]
        #[cxx_name = "numberText"]
        fn number_text(self: Pin<&mut Vfx>, number: f64) -> QString;

        // Commands that make something named: `{"id", "existing"}` (the name was taken, nothing
        // was made), empty on failure.
        #[qinvokable]
        #[cxx_name = "addDay"]
        fn add_day(self: Pin<&mut Vfx>, name: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "addProject"]
        fn add_project(self: Pin<&mut Vfx>, name: &QString) -> QString;

        // Commands that make something: its id, empty on failure.
        #[qinvokable]
        #[cxx_name = "firstTake"]
        fn first_take(
            self: Pin<&mut Vfx>,
            day_id: &QString,
            picture: &QString,
            setup: &QString,
            answers_json: &QString,
        ) -> QString;
        #[qinvokable]
        #[cxx_name = "nextTake"]
        fn next_take(self: Pin<&mut Vfx>, take_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "newSetup"]
        fn new_setup(
            self: Pin<&mut Vfx>,
            take_id: &QString,
            picture: &QString,
            setup: &QString,
            answers_json: &QString,
        ) -> QString;
        #[qinvokable]
        #[cxx_name = "addSplat"]
        fn add_splat(self: Pin<&mut Vfx>, day_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "addLens"]
        fn add_lens(self: Pin<&mut Vfx>, name: &QString, details: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "addFilter"]
        fn add_filter(self: Pin<&mut Vfx>, name: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "addField"]
        fn add_field(
            self: Pin<&mut Vfx>,
            level: &QString,
            label: &QString,
            kind: &QString,
        ) -> QString;

        // `{id, existing}` as `addProject`: `existing` when the name is taken, nothing renamed.
        #[qinvokable]
        #[cxx_name = "renameProject"]
        fn rename_project(self: Pin<&mut Vfx>, project_id: &QString, name: &QString) -> QString;

        // Commands that change something: true when it was saved.
        #[qinvokable]
        #[cxx_name = "removeProject"]
        fn remove_project(self: Pin<&mut Vfx>, project_id: &QString) -> bool;
        #[qinvokable]
        fn restore(
            self: Pin<&mut Vfx>,
            project_id: &QString,
            kind: &QString,
            key: &QString,
        ) -> bool;
        #[qinvokable]
        #[cxx_name = "mergeCopy"]
        fn merge_copy(self: Pin<&mut Vfx>, name: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "openProject"]
        fn open_project(self: Pin<&mut Vfx>, project_id: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "openDay"]
        fn open_day(self: Pin<&mut Vfx>, project_id: &QString, day_id: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "editDay"]
        fn edit_day(self: Pin<&mut Vfx>, day_id: &QString, name: &QString, date: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setSlate"]
        fn set_slate(
            self: Pin<&mut Vfx>,
            take_id: &QString,
            picture: &QString,
            setup: &QString,
            take: i32,
        ) -> bool;
        #[qinvokable]
        #[cxx_name = "setTime"]
        fn set_time(self: Pin<&mut Vfx>, take_id: &QString, time: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setSplatRoom"]
        fn set_splat_room(self: Pin<&mut Vfx>, splat_id: &QString, room: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setSplatLight"]
        fn set_splat_light(self: Pin<&mut Vfx>, splat_id: &QString, light: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setSplatTime"]
        fn set_splat_time(self: Pin<&mut Vfx>, splat_id: &QString, time: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "splatNow"]
        fn splat_now(self: Pin<&mut Vfx>, splat_id: &QString) -> bool;
        #[qinvokable]
        fn remove(self: Pin<&mut Vfx>, kind: &QString, id: &QString) -> bool;
        /// True when the value was written; false on failure or when it was there already.
        #[qinvokable]
        #[cxx_name = "setValue"]
        fn set_value(
            self: Pin<&mut Vfx>,
            kind: &QString,
            id: &QString,
            field: &QString,
            value_json: &QString,
        ) -> bool;
        /// How many later takes still lack `field` (QA Q3-05); 0 on failure.
        #[qinvokable]
        #[cxx_name = "gapFollowers"]
        fn gap_followers(self: Pin<&mut Vfx>, take_id: &QString, field: &QString) -> i32;
        /// Copies the take's value of `field` into those takes.
        #[qinvokable]
        #[cxx_name = "fillFollowers"]
        fn fill_followers(self: Pin<&mut Vfx>, take_id: &QString, field: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "editLens"]
        fn edit_lens(self: Pin<&mut Vfx>, lens_id: &QString, edit_json: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "editFilter"]
        fn edit_filter(self: Pin<&mut Vfx>, filter_id: &QString, edit_json: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "editField"]
        fn edit_field(self: Pin<&mut Vfx>, field_id: &QString, edit_json: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "moveField"]
        fn move_field(self: Pin<&mut Vfx>, field_id: &QString, step: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "removeField"]
        fn remove_field(self: Pin<&mut Vfx>, field_id: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setProject"]
        fn set_project(self: Pin<&mut Vfx>, name: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setSettings"]
        fn set_settings(
            self: Pin<&mut Vfx>,
            scan_gap_h: f64,
            day_start: &QString,
            day_end: &QString,
            focus_unit: &QString,
        ) -> bool;
        #[qinvokable]
        #[cxx_name = "setFirstDay"]
        fn set_first_day(self: Pin<&mut Vfx>, name: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setPrefs"]
        fn set_prefs(self: Pin<&mut Vfx>, theme: &QString, language: &QString) -> bool;

        // Joining (LF-05): the notes as JSON, empty on failure; joining days: true when saved.
        #[qinvokable]
        #[cxx_name = "joinProjects"]
        fn join_projects(self: Pin<&mut Vfx>, older: &QString, younger: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "joinDays"]
        fn join_days(
            self: Pin<&mut Vfx>,
            project_id: &QString,
            older: &QString,
            younger: &QString,
        ) -> bool;

        // Transfer: files lie in the outbox, the platform moves them.
        #[qinvokable]
        #[cxx_name = "exportDay"]
        fn export_day(self: Pin<&mut Vfx>, day_id: &QString) -> QString;
        #[qinvokable]
        fn backup(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "importFile"]
        fn import_file(self: Pin<&mut Vfx>, file_name: &QString, mode: &QString) -> QString;

        // The WebDAV account (LF-70). The password and the certificates (PEM) come from the
        // platform through the page; neither is kept.
        #[qinvokable]
        #[cxx_name = "accountView"]
        fn account_view(self: Pin<&mut Vfx>) -> QString;
        /// The keystore name of the password when a sync is due at start; empty for none.
        #[qinvokable]
        #[cxx_name = "startSyncKey"]
        fn start_sync_key(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "setAccount"]
        fn set_account(self: Pin<&mut Vfx>, url: &QString, user: &QString) -> bool;
        /// `roots` checks the server's certificate, `off` (debug builds only) does not.
        #[qinvokable]
        #[cxx_name = "setCertificates"]
        fn set_certificates(self: Pin<&mut Vfx>, check: &QString) -> bool;
        /// Logs in beside the pages; `accountChecked` brings the answer.
        #[qinvokable]
        #[cxx_name = "checkAccount"]
        fn check_account(self: Pin<&mut Vfx>, password: &QString, certificates: &QString);

        /// The check of the account ended: the key of the failure's text, empty when the
        /// server took the login.
        #[qsignal]
        #[cxx_name = "accountChecked"]
        fn account_checked(self: Pin<&mut Vfx>, key: QString);

        /// Lists the subfolders of `path` in the account beside the pages; `foldersListed`
        /// brings the answer.
        #[qinvokable]
        #[cxx_name = "listFolders"]
        fn list_folders(
            self: Pin<&mut Vfx>,
            password: &QString,
            certificates: &QString,
            path: &QString,
        );

        /// The listing ended: JSON `{key, path, folders: [{name, path, project}]}`; `key` is
        /// empty when it worked, else the key of the failure's text.
        #[qsignal]
        #[cxx_name = "foldersListed"]
        fn folders_listed(self: Pin<&mut Vfx>, answer: QString);

        // The link to a Klappe project and the sync with it (E-19 to E-23).
        /// `{folder, shots}` of the project shown; `folder` empty without a link.
        #[qinvokable]
        #[cxx_name = "klappeView"]
        fn klappe_view(self: Pin<&mut Vfx>) -> QString;
        /// The row that asks the setup's shot (LF-73) as JSON, `null` without a link; `takeId`
        /// empty for a setup not yet made.
        #[qinvokable]
        #[cxx_name = "shotRow"]
        fn shot_row(
            self: Pin<&mut Vfx>,
            picture: &QString,
            setup: &QString,
            take_id: &QString,
        ) -> QString;
        /// Sets the shot of the take's setup: a number of the plan or free text; empty clears.
        #[qinvokable]
        #[cxx_name = "setShot"]
        fn set_shot(self: Pin<&mut Vfx>, take_id: &QString, text: &QString) -> bool;

        /// Sets the scan (splat) of a take (LF-17); an empty `splatId` is "no scan".
        #[qinvokable]
        #[cxx_name = "setTakeSplat"]
        fn set_take_splat(self: Pin<&mut Vfx>, take_id: &QString, splat_id: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "linkKlappe"]
        fn link_klappe(self: Pin<&mut Vfx>, folder: &QString) -> bool;
        /// Syncs beside the pages; `klappeSynced` brings the answer.
        #[qinvokable]
        #[cxx_name = "syncKlappe"]
        fn sync_klappe(self: Pin<&mut Vfx>, password: &QString, certificates: &QString);

        /// The sync ended: JSON `{key, report}`, `key` the failure's text (empty for none),
        /// `report` what it found (`null` when it failed before taking anything).
        #[qsignal]
        #[cxx_name = "klappeSynced"]
        fn klappe_synced(self: Pin<&mut Vfx>, answer: QString);
    }
}
