//! The `Sucher` QML object: declaration only. The calls are in `sucher/calls.rs`.

// cxx-qt generates the FFI; the bridge has no hand-written unsafe code.
#![allow(unsafe_code)]
// `foot` and `keep` take what the finder knows as separate numbers: that is the call QML makes.
#![allow(clippy::too_many_arguments)]

mod calls;
mod report;

use cxx_qt_lib::QString;

/// Backing data of `Sucher`.
#[derive(Debug, Default)]
pub struct SucherRust {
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
        /// Catalogue key (`ui.error.*`) of the last failed command of `Sucher`, empty after a
        /// command that worked.
        #[qproperty(QString, error)]
        /// English detail of the last failure, for the log.
        #[qproperty(QString, detail)]
        type Sucher = super::SucherRust;

        /// A command changed the data; `Main.qml` forwards it to `Shell.bump`.
        #[qsignal]
        fn changed(self: Pin<&mut Sucher>);

        /// A command failed; its `ui.error.*` key.
        #[qsignal]
        fn failed(self: Pin<&mut Sucher>, key: QString);

        /// Never sent yet: the module has no trash. The window listens to it on every module.
        #[qsignal]
        fn removed(
            self: Pin<&mut Sucher>,
            project_id: QString,
            kind: QString,
            key: QString,
            kind_text: QString,
        );

        // Views: JSON of what a page shows, empty on failure.

        /// Whether a project is open; without one there is no Sucher.
        #[qinvokable]
        #[cxx_name = "hasProject"]
        fn has_project(self: Pin<&mut Sucher>) -> bool;
        /// The locations of the Klappe project by name, `[{id, name}]`.
        #[qinvokable]
        fn places(self: Pin<&mut Sucher>) -> QString;
        /// `{id, name}` of the location of the newest still that has one, or `null`.
        #[qinvokable]
        #[cxx_name = "lastPlace"]
        fn last_place(self: Pin<&mut Sucher>) -> QString;
        /// The living stills at a location (empty: without one), newest first,
        /// `[{id, name, note, place, placeName, file, time, focal, format}]`.
        #[qinvokable]
        fn stills(self: Pin<&mut Sucher>, place: &QString) -> QString;
        /// The locations with their newest stills, `[{id, name, count, newest: [still]}]`, those
        /// without a location (id "") first.
        #[qinvokable]
        fn gallery(self: Pin<&mut Sucher>) -> QString;
        /// The still's picture in the outbox under a speaking name; its path as a JSON text, empty
        /// on failure.
        #[qinvokable]
        fn share(self: Pin<&mut Sucher>, id: &QString) -> QString;
        /// The same for all stills of a location ("" for those without one), as a ZIP.
        #[qinvokable]
        #[cxx_name = "sharePlace"]
        fn share_place(self: Pin<&mut Sucher>, place: &QString) -> QString;
        /// The project's camera format, `{name, width_mm, height_mm}`.
        #[qinvokable]
        fn format(self: Pin<&mut Sucher>) -> QString;
        /// The formats to choose from, `[{name, width_mm, height_mm}]`.
        #[qinvokable]
        fn formats(self: Pin<&mut Sucher>) -> QString;
        /// The line under the picture, `{title, sub, more, place, when}`. `frame_w` not above 0:
        /// no frame; `lut` or `place` empty: none; `lat` or `lon` NaN: no position.
        #[qinvokable]
        fn foot(
            self: Pin<&mut Sucher>,
            focal_mm: f64,
            frame_w: f64,
            frame_h: f64,
            lut: &QString,
            place: &QString,
            lat: f64,
            lon: f64,
        ) -> QString;
        /// What the line can show beside the focal length, `[{key, name, shown}]`.
        #[qinvokable]
        #[cxx_name = "footFields"]
        fn foot_fields(self: Pin<&mut Sucher>) -> QString;
        /// The frame lines and the LUT over the picture, `{frame_on, frame_ratio, lut, lut_on, fill}`.
        #[qinvokable]
        fn look(self: Pin<&mut Sucher>) -> QString;
        /// The focal lengths offered, `{kind: "set"|"zoom", set: [mm], zoom_min, zoom_max}`.
        #[qinvokable]
        fn lenses(self: Pin<&mut Sucher>) -> QString;
        /// A focal length as typed, in mm; 0 for what is none.
        #[qinvokable]
        fn focal(self: &Sucher, text: &QString) -> f64;
        /// This phone's true focal length over the one it tells; 1 until matched.
        #[qinvokable]
        fn scale(self: Pin<&mut Sucher>) -> f64;

        // Commands.

        /// Keeps the JPEG `file` of the outbox as a still in the project's format (arguments as
        /// in `foot`); its id, empty on failure.
        #[qinvokable]
        fn keep(
            self: Pin<&mut Sucher>,
            file: &QString,
            focal_mm: f64,
            frame_w: f64,
            frame_h: f64,
            lut: &QString,
            place: &QString,
            lat: f64,
            lon: f64,
        ) -> QString;
        #[qinvokable]
        #[cxx_name = "setFormat"]
        fn set_format(
            self: Pin<&mut Sucher>,
            name: &QString,
            width_mm: f64,
            height_mm: f64,
        ) -> bool;
        /// Keeps what the line shows, a JSON list of keys.
        #[qinvokable]
        #[cxx_name = "setFootFields"]
        fn set_foot_fields(self: Pin<&mut Sucher>, json: &QString) -> bool;
        /// Keeps the look given as `look` reads it.
        #[qinvokable]
        #[cxx_name = "setLook"]
        fn set_look(self: Pin<&mut Sucher>, json: &QString) -> bool;
        /// Keeps the focal lengths given as `lenses` reads them.
        #[qinvokable]
        #[cxx_name = "setLenses"]
        fn set_lenses(self: Pin<&mut Sucher>, json: &QString) -> bool;
        /// Keeps the match of this phone's lenses, for every project.
        #[qinvokable]
        #[cxx_name = "setScale"]
        fn set_scale(self: Pin<&mut Sucher>, scale: f64) -> bool;
        /// Assigns a still to a location; empty takes it away.
        #[qinvokable]
        #[cxx_name = "setPlace"]
        fn set_place(self: Pin<&mut Sucher>, id: &QString, place: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setName"]
        fn set_name(self: Pin<&mut Sucher>, id: &QString, text: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "setNote"]
        fn set_note(self: Pin<&mut Sucher>, id: &QString, text: &QString) -> bool;
        /// Hides a still; its picture stays.
        #[qinvokable]
        fn remove(self: Pin<&mut Sucher>, id: &QString) -> bool;
    }
}
