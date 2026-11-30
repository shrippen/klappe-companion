//! Which text key names which field of an entity's JSON, and the choices a field offers.
//! A field is addressed by its path in the entity's JSON, e.g. `scan.time`.

use companion_vfx::{
    AfterShoot, Bewegung, Day, FokusringArt, Hdri, Lens, Optik, OsmoObjektiv, OsmoProfil, Profil,
    Run, Scan, Settings, Setup, Sheet, Take, Traeger, VfxArt, VfxTask,
};
use serde::Serialize;

use super::views::{ChoiceView, LabelView, OptionView};
use crate::session::Session;

/// `(field path, text key)` of every field a page shows.
pub(super) type Table = &'static [(&'static str, &'static str)];

pub(super) const DAY: Table = &[("name", Day::NAME), ("date", Day::DATE)];

pub(super) const RUN: Table = &[
    ("name", Run::NAME),
    ("room", Run::ROOM),
    ("notes", Run::NOTES),
    ("scan.in_light", Scan::IN_LIGHT),
    ("scan.time", Scan::TIME),
    ("scan.pattern", Scan::PATTERN),
    ("scan.osmo", Scan::OSMO),
    ("scan.osmo_clips", Scan::OSMO_CLIPS),
    ("scan.nikon", Scan::NIKON),
    ("scan.nikon_count", Scan::NIKON_COUNT),
    ("scan.nikon_first", Scan::NIKON_FIRST),
    ("scan.nikon_last", Scan::NIKON_LAST),
    ("scan.color_card", Scan::COLOR_CARD),
    ("scan.color_card_clip", Scan::COLOR_CARD_CLIP),
    ("hdri.position", Hdri::POSITION),
    ("hdri.height_cm", Hdri::HEIGHT),
    ("hdri.iso", Hdri::ISO),
    ("hdri.white_balance_k", Hdri::WHITE_BALANCE),
    ("hdri.exposure_count", Hdri::EXPOSURE_COUNT),
    ("hdri.shutter_s", Hdri::SHUTTER),
    ("hdri.first_file", Hdri::FIRST_FILE),
    ("hdri.last_file", Hdri::LAST_FILE),
    ("hdri.time", Hdri::TIME),
    ("hdri.fixed_iso_wb", Hdri::FIXED_ISO_WB),
    ("hdri.color_card", Hdri::COLOR_CARD),
    ("after.folders", AfterShoot::FOLDERS),
    ("after.backup", AfterShoot::BACKUP),
    ("after.clean_plate", AfterShoot::CLEAN_PLATE),
    ("after.clean_plate_clip", AfterShoot::CLEAN_PLATE_CLIP),
];

pub(super) const SETUP: Table = &[
    ("scene", Setup::SCENE),
    ("number", Setup::NUMBER),
    ("camera", Setup::CAMERA),
    ("tasks", Setup::TASKS),
    ("tasks_note", Setup::TASKS_NOTE),
    ("lens_id", Setup::LENS),
    ("focal_mm", Setup::FOCAL),
    ("optics", Setup::OPTICS),
    ("squeeze", Setup::SQUEEZE),
    ("aperture", Setup::APERTURE),
    ("fps", Setup::FPS),
    ("shutter", Setup::SHUTTER),
    ("iso", Setup::ISO),
    ("white_balance_k", Setup::WHITE_BALANCE),
    ("tint", Setup::TINT),
    ("hero_profile", Setup::HERO_PROFILE),
    ("resolution", Setup::RESOLUTION),
    ("movement", Setup::MOVEMENT),
    ("height_cm", Setup::HEIGHT),
    ("osmo_profile", Setup::OSMO_PROFILE),
    ("osmo_lens", Setup::OSMO_LENS),
    ("osmo_fixed", Setup::OSMO_FIXED),
    ("ring_whole", Setup::RING_WHOLE),
    ("ring.kind", Setup::RING_KIND),
    ("ring.carrier", Setup::RING_CARRIER),
    ("ring.diameter_mm", Setup::RING_DIAMETER),
    ("ring.stroke_mm", Setup::RING_STROKE),
    ("ring_sweep", Setup::RING_SWEEP),
    ("ring_sweep_clip", Setup::RING_SWEEP_CLIP),
    ("ring_in_klecks", Setup::RING_IN_KLECKS),
    ("ring_klecks_name", Setup::RING_KLECKS_NAME),
    ("ring_note", Setup::RING_NOTE),
    ("notes", Setup::NOTES),
];

pub(super) const TAKE: Table = &[
    ("name", Take::NAME),
    ("hero_clip", Take::HERO_CLIP),
    ("osmo_clip", Take::OSMO_CLIP),
    ("pattern_near", Take::PATTERN_NEAR),
    ("pattern_from_s", Take::PATTERN_FROM),
    ("pattern_to_s", Take::PATTERN_TO),
    ("clap_audible", Take::CLAP),
    ("offset_s", Take::OFFSET),
    ("vfx", Take::VFX),
    ("vfx.from_frame", VfxTask::FROM_FRAME),
    ("vfx.to_frame", VfxTask::TO_FRAME),
    ("vfx.text", VfxTask::TEXT),
    ("focus_start", Take::FOCUS_START),
    ("focus_end", Take::FOCUS_END),
    ("useful", Take::USEFUL),
    ("notes", Take::NOTES),
    ("time", Take::TIME),
];

pub(super) const LENS: Table = &[
    ("name", Lens::NAME),
    ("focal_mm", Setup::FOCAL),
    ("optics", Setup::OPTICS),
    ("squeeze", Setup::SQUEEZE),
    ("ring.kind", Setup::RING_KIND),
    ("ring.carrier", Setup::RING_CARRIER),
    ("ring.diameter_mm", Setup::RING_DIAMETER),
    ("ring.stroke_mm", Setup::RING_STROKE),
];

pub(super) const SETTINGS: Table = &[
    ("project", Sheet::PROJECT),
    ("scan_gap_h", Settings::SCAN_GAP),
    ("day_start", Settings::DAY_START),
    ("day_end", Settings::DAY_END),
];

/// The field that a checklist point's key belongs to.
pub(super) fn field_of(table: Table, key: &str) -> Option<&'static str> {
    table
        .iter()
        .find(|(_, k)| *k == key)
        .map(|(field, _)| *field)
}

impl Session {
    pub(super) fn labels(&self, table: Table) -> Vec<LabelView> {
        table
            .iter()
            .map(|(field, key)| LabelView {
                field,
                text: self.text(key).to_string(),
            })
            .collect()
    }

    /// The options of a choice field: the value to store and the text to show.
    fn choice<T: Serialize>(
        &self,
        field: &'static str,
        items: &[T],
        key: impl Fn(&T) -> &'static str,
    ) -> ChoiceView {
        let options = items
            .iter()
            .map(|item| OptionView {
                value: serde_json::to_value(item)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default(),
                text: self.text(key(item)).to_string(),
            })
            .collect();

        ChoiceView { field, options }
    }

    fn optics(&self) -> ChoiceView {
        self.choice("optics", &Optik::ALL, Optik::key)
    }

    fn ring_kind(&self) -> ChoiceView {
        self.choice("ring.kind", &FokusringArt::ALL, FokusringArt::key)
    }

    fn ring_carrier(&self) -> ChoiceView {
        self.choice("ring.carrier", &Traeger::ALL, Traeger::key)
    }

    /// The `hero_profile` kinds; a free text goes in `{"kind": "custom", "name": ...}`.
    fn profile(&self) -> ChoiceView {
        let kinds = [
            ("n_log", Profil::NLog),
            ("custom", Profil::Custom(String::new())),
        ];
        let options = kinds
            .iter()
            .map(|(value, profile)| OptionView {
                value: (*value).to_string(),
                text: self.text(profile.key()).to_string(),
            })
            .collect();

        ChoiceView {
            field: "hero_profile",
            options,
        }
    }

    pub(super) fn setup_choices(&self) -> Vec<ChoiceView> {
        vec![
            self.choice("tasks", &VfxArt::ALL, VfxArt::key),
            self.optics(),
            self.profile(),
            self.choice("movement", &Bewegung::ALL, Bewegung::key),
            self.choice("osmo_profile", &OsmoProfil::ALL, OsmoProfil::key),
            self.choice("osmo_lens", &OsmoObjektiv::ALL, OsmoObjektiv::key),
            self.ring_kind(),
            self.ring_carrier(),
        ]
    }

    pub(super) fn take_choices(&self) -> Vec<ChoiceView> {
        vec![self.choice("vfx.art", &VfxArt::ALL, VfxArt::key)]
    }

    pub(super) fn lens_choices(&self) -> Vec<ChoiceView> {
        vec![self.optics(), self.ring_kind(), self.ring_carrier()]
    }
}
