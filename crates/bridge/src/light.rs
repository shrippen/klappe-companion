//! The `Light` QML object: declaration only. The calls are in `light/calls.rs`.

// cxx-qt generates the FFI; the bridge has no hand-written unsafe code.
#![allow(unsafe_code)]

mod calls;
mod report;

use cxx_qt_lib::QString;

/// Backing data of `Light`.
#[derive(Debug, Default)]
pub struct LightRust {
    error: QString,
    detail: QString,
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
        #[qml_singleton]
        /// Catalogue key (`ui.error.*`) of the last failed command of `Light`, empty after a
        /// command that worked.
        #[qproperty(QString, error)]
        /// English detail of the last failure, for the log.
        #[qproperty(QString, detail)]
        type Light = super::LightRust;

        /// A command changed the data; `Main.qml` forwards it to `Shell.bump`.
        #[qsignal]
        fn changed(self: Pin<&mut Light>);

        /// A command failed; its `ui.error.*` key.
        #[qsignal]
        fn failed(self: Pin<&mut Light>, key: QString);

        /// Never sent: the module has no trash (a measurement is asked for before it goes). The
        /// window listens to it on every module.
        #[qsignal]
        fn removed(
            self: Pin<&mut Light>,
            project_id: QString,
            kind: QString,
            key: QString,
            kind_text: QString,
        );

        // Measuring: `frame` is the JSON of `FixedCamera.frame`. Nothing is saved, so the pages do
        // not read again.

        /// What two frames at two exposures say about the camera: JSON `{usable, note}`.
        #[qinvokable]
        fn response(self: Pin<&mut Light>, full: &QString, half: &QString) -> QString;
        /// One frame measured as JSON, `null` without light in it; empty on failure.
        #[qinvokable]
        fn measure(self: Pin<&mut Light>, frame: &QString) -> QString;

        // Commands.

        /// Takes the grey card in the middle of the frame.
        #[qinvokable]
        #[cxx_name = "takeCard"]
        fn take_card(self: Pin<&mut Light>, frame: &QString) -> bool;
        /// Keeps the last frame measured, with the picture `file` of the outbox (empty: none);
        /// the measurement's id, empty on failure.
        #[qinvokable]
        fn keep(self: Pin<&mut Light>, file: &QString) -> QString;
        /// The line under a picture about to be kept as JSON, `{title, sub, more, place, when}`.
        #[qinvokable]
        fn foot(self: Pin<&mut Light>) -> QString;
        /// Keeps the picture `file` of the outbox, the view as seen; its id, empty on failure.
        #[qinvokable]
        #[cxx_name = "keepPicture"]
        fn keep_picture(self: Pin<&mut Light>, file: &QString) -> QString;
        /// Metres as typed; empty takes the distance away.
        #[qinvokable]
        #[cxx_name = "setDistance"]
        fn set_distance(self: Pin<&mut Light>, metres: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "toggleCheck"]
        fn toggle_check(self: Pin<&mut Light>, check: &QString) -> bool;

        /// As `toggleCheck`, also for the wall just kept.
        #[qinvokable]
        #[cxx_name = "toggleKeptCheck"]
        fn toggle_kept_check(self: Pin<&mut Light>, check: &QString) -> bool;

        /// The project's list of checks as JSON, `{checks: [{id, name, done}], own}`; `own` once it
        /// was changed.
        #[qinvokable]
        fn checks(self: Pin<&mut Light>) -> QString;
        #[qinvokable]
        #[cxx_name = "addCheck"]
        fn add_check(self: Pin<&mut Light>, name: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "renameCheck"]
        fn rename_check(self: Pin<&mut Light>, id: &QString, name: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "removeCheck"]
        fn remove_check(self: Pin<&mut Light>, id: &QString) -> bool;
        /// The standard checks again.
        #[qinvokable]
        #[cxx_name = "resetChecks"]
        fn reset_checks(self: Pin<&mut Light>) -> bool;

        /// The checks are being asked: not again in this setup.
        #[qinvokable]
        #[cxx_name = "checksAsked"]
        fn checks_asked(self: Pin<&mut Light>) -> bool;
        #[qinvokable]
        #[cxx_name = "nextSetup"]
        fn next_setup(self: Pin<&mut Light>) -> bool;
        #[qinvokable]
        fn rename(self: Pin<&mut Light>, id: &QString, name: &QString) -> bool;
        #[qinvokable]
        fn remove(self: Pin<&mut Light>, id: &QString) -> bool;

        /// Loads a `.cube` file the platform copied into the outbox (`Platform.copyIn`); `name` is
        /// the file's name, for a LUT without a title. Its id, empty with `failed`.
        #[qinvokable]
        #[cxx_name = "addLut"]
        fn add_lut(self: Pin<&mut Light>, file: &QString, name: &QString) -> QString;
        /// The loaded LUTs as JSON, `[{id, name, input, here}]`: `here`
        /// once its file is on this device; input "logc3", "acescct" or "rec709".
        #[qinvokable]
        fn luts(self: Pin<&mut Light>) -> QString;
        /// Says which space a LUT expects ("logc3", "acescct", "rec709").
        #[qinvokable]
        #[cxx_name = "setLutInput"]
        fn set_lut_input(self: Pin<&mut Light>, id: &QString, input: &QString) -> bool;
        /// Removes a LUT and its files for good.
        #[qinvokable]
        #[cxx_name = "removeLut"]
        fn remove_lut(self: Pin<&mut Light>, id: &QString) -> bool;
        /// The picture view's colour chain as JSON, `{strip, size, matrix, encode}`, or `null`
        /// while no LUT is shown.
        #[qinvokable]
        fn chain(self: Pin<&mut Light>) -> QString;
        /// The chain of a loaded LUT, for a page with its own choice (the Sucher); `null` once it
        /// is removed.
        #[qinvokable]
        #[cxx_name = "chainOf"]
        fn chain_of(self: Pin<&mut Light>, id: &QString) -> QString;
        /// The bands of the chosen false colour template as JSON, `[{from, to, color}]`: levels
        /// 0 to 1 of the picture's luma, colours as Kante names them; `[]` for the wall's own.
        #[qinvokable]
        fn bands(self: Pin<&mut Light>) -> QString;
        /// The false colour templates to choose as JSON, `[{value, text, own}]`: `value` is what the
        /// look calls a maker's, or the id of the project's own.
        #[qinvokable]
        fn templates(self: Pin<&mut Light>) -> QString;
        /// Makes an own template of the scale shown and shows it; its id, empty on failure.
        #[qinvokable]
        #[cxx_name = "addTemplate"]
        fn add_template(self: Pin<&mut Light>) -> QString;
        /// An own template as JSON, `{name, bands: [{from, to, low, high, color}], colors:
        /// [{color, text}], room}`: `from` and `to` percent as typed, `low` and `high` from 0 to 1.
        #[qinvokable]
        #[cxx_name = "ownTemplate"]
        fn own_template(self: Pin<&mut Light>, id: &QString) -> QString;
        /// Keeps an own template typed as JSON, `{name, bands: [{from, to, color}]}`; false while
        /// its bands cannot be shown, the one before then stays.
        #[qinvokable]
        #[cxx_name = "setTemplate"]
        fn set_template(self: Pin<&mut Light>, id: &QString, json: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "addBand"]
        fn add_band(self: Pin<&mut Light>, id: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "removeTemplate"]
        fn remove_template(self: Pin<&mut Light>, id: &QString) -> bool;
        /// The settings of the analysis views as JSON; empty on failure.
        #[qinvokable]
        #[cxx_name = "look"]
        fn look(self: Pin<&mut Light>) -> QString;
        /// Keeps the settings given as JSON (`look` as it reads); false, with `failed`, if one is
        /// wrong.
        #[qinvokable]
        #[cxx_name = "setLook"]
        fn set_look(self: Pin<&mut Light>, json: &QString) -> bool;

        /// The frames to choose, `[{id, text, ratio}]`; `id` is "" for a usual one.
        #[qinvokable]
        fn frames(self: Pin<&mut Light>) -> QString;
        /// Keeps a frame typed as width and height for the project; its ratio, 0 if they make none.
        #[qinvokable]
        #[cxx_name = "addFrame"]
        fn add_frame(self: Pin<&mut Light>, width: &QString, height: &QString) -> f64;
        /// Takes a frame out of the project.
        #[qinvokable]
        #[cxx_name = "removeFrame"]
        fn remove_frame(self: Pin<&mut Light>, id: &QString) -> bool;

        // Views: JSON of what a page shows, empty on failure.
        #[qinvokable]
        #[cxx_name = "homeView"]
        fn home_view(self: Pin<&mut Light>) -> QString;
        #[qinvokable]
        #[cxx_name = "measurementView"]
        fn measurement_view(self: Pin<&mut Light>, id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "pictureView"]
        fn picture_view(self: Pin<&mut Light>, id: &QString) -> QString;
        /// The picture of a kept picture or measurement in the outbox under a speaking name; its
        /// path as a JSON text, empty on failure.
        #[qinvokable]
        fn share(self: Pin<&mut Light>, id: &QString) -> QString;
    }
}
