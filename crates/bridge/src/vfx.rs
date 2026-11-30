//! The `Vfx` QML object: declaration only. The calls are in `vfx/`, one file per area.

// cxx-qt generates the FFI; the bridge has no hand-written unsafe code.
#![allow(unsafe_code)]

mod call;
mod commands;
mod transfer;
mod views;

use companion_services::{Language, Session};
use cxx_qt_lib::QString;

/// Backing data of `Vfx`.
#[derive(Debug, Default)]
pub struct VfxRust {
    ready: bool,
    error: QString,
    revision: i32,
    pub(crate) session: Option<Session>,
    pub(crate) language: Option<Language>,
}

#[cxx_qt::bridge]
pub(crate) mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// The session is open.
        #[qproperty(bool, ready)]
        /// Text of the last failure, empty when the last call worked.
        #[qproperty(QString, error)]
        /// Counts every successful command or patch; pages read their view again.
        #[qproperty(i32, revision)]
        type Vfx = super::VfxRust;

        #[qinvokable]
        fn open(self: Pin<&mut Vfx>, data_dir: &QString, outbox_dir: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "startView"]
        fn start_view(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "dayView"]
        fn day_view(self: Pin<&mut Vfx>, day_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "runView"]
        fn run_view(self: Pin<&mut Vfx>, run_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "setupView"]
        fn setup_view(self: Pin<&mut Vfx>, setup_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "takeView"]
        fn take_view(self: Pin<&mut Vfx>, take_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "openList"]
        fn open_list(self: Pin<&mut Vfx>, day_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "lensList"]
        fn lens_list(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "lensView"]
        fn lens_view(self: Pin<&mut Vfx>, lens_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "settingsView"]
        fn settings_view(self: Pin<&mut Vfx>) -> QString;

        #[qinvokable]
        #[cxx_name = "addDay"]
        fn add_day(self: Pin<&mut Vfx>, name: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "addRun"]
        fn add_run(self: Pin<&mut Vfx>, day_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "addSetup"]
        fn add_setup(self: Pin<&mut Vfx>, run_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "addTake"]
        fn add_take(self: Pin<&mut Vfx>, setup_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "addLens"]
        fn add_lens(self: Pin<&mut Vfx>, name: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "nextTake"]
        fn next_take(self: Pin<&mut Vfx>, take_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "duplicateSetup"]
        fn duplicate_setup(self: Pin<&mut Vfx>, setup_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "duplicateRun"]
        fn duplicate_run(self: Pin<&mut Vfx>, run_id: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "applyLens"]
        fn apply_lens(self: Pin<&mut Vfx>, setup_id: &QString, lens_id: &QString) -> bool;
        #[qinvokable]
        fn remove(self: Pin<&mut Vfx>, kind: &QString, id: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "stampNow"]
        fn stamp_now(self: Pin<&mut Vfx>, run_id: &QString, field: &QString) -> bool;
        #[qinvokable]
        fn patch(self: Pin<&mut Vfx>, kind: &QString, id: &QString, fields_json: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setProject"]
        fn set_project(self: Pin<&mut Vfx>, name: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "patchSettings"]
        fn patch_settings(self: Pin<&mut Vfx>, fields_json: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "exportRun"]
        fn export_run(self: Pin<&mut Vfx>, run_id: &QString) -> QString;
        #[qinvokable]
        fn backup(self: Pin<&mut Vfx>) -> QString;
        #[qinvokable]
        #[cxx_name = "importFile"]
        fn import_file(self: Pin<&mut Vfx>, file_name: &QString, mode: &QString) -> bool;
    }
}
