//! LF-77: the VFX shots of the scenes that have takes on a day.

use klappe_datenblatt::{FieldId, Value};
use uuid::Uuid;

use super::super::klappe::{PlanVfx, VfxShot};
use super::super::views::{DayShot, DayShotsView, ShotState};
use crate::i18n::fill;
use crate::session::Session;

pub(crate) const NO_LINK_KEY: &str = "ui.shots.note.no_link";
pub(crate) const NO_COPY_KEY: &str = "ui.shots.note.no_copy";
pub(crate) const UNREADABLE_KEY: &str = "ui.shots.note.unreadable";
pub(crate) const NONE_KEY: &str = "ui.shots.note.none";
pub(crate) const STATE_OPEN_KEY: &str = "ui.shots.state.open";
pub(crate) const STATE_SHOT_KEY: &str = "ui.shots.state.shot";
pub(crate) const TAKES_KEY: &str = "ui.shots.takes";

/// Every key above, for the catalogue tests.
#[cfg(test)]
pub(crate) const SHOTS_KEYS: [&str; 7] = [
    NO_LINK_KEY,
    NO_COPY_KEY,
    UNREADABLE_KEY,
    NONE_KEY,
    STATE_OPEN_KEY,
    STATE_SHOT_KEY,
    TAKES_KEY,
];

/// The standard field of a new setup that says an HDRI was taken.
const HDRI_FIELD: &str = "hdri";

/// The takes that reference a shot, and whether one of its setups took an HDRI.
#[derive(Default)]
struct Seen {
    today: usize,
    total: usize,
    hdri: bool,
}

impl Session {
    /// The VFX shots of the scenes with at least one take on `day`, scene by scene, each with
    /// its state. Never an error: without link, copy or a readable copy the list is empty
    /// and says why.
    pub fn day_shots(&self, day: Uuid) -> DayShotsView {
        let plan = match self.vfx_shots() {
            PlanVfx::NoLink => return self.no_shots(NO_LINK_KEY),
            PlanVfx::NoCopy => return self.no_shots(NO_COPY_KEY),
            PlanVfx::Unreadable => return self.no_shots(UNREADABLE_KEY),
            PlanVfx::Shots(shots) => shots,
        };

        let pictures: Vec<String> = self
            .sheet()
            .takes_of(day)
            .map(|t| t.slate.v.picture.clone())
            .collect();
        let shots: Vec<DayShot> = plan
            .iter()
            .filter(|s| pictures.contains(&s.scene))
            .map(|s| self.day_shot(s, day))
            .collect();
        if shots.is_empty() {
            return self.no_shots(NONE_KEY);
        }

        DayShotsView {
            note: None,
            linkable: false,
            shots,
        }
    }

    fn no_shots(&self, key: &str) -> DayShotsView {
        DayShotsView {
            note: Some(self.text(key).to_string()),
            linkable: key == NO_LINK_KEY,
            shots: Vec::new(),
        }
    }

    fn day_shot(&self, shot: &VfxShot, day: Uuid) -> DayShot {
        let seen = self.seen(&shot.id, day);
        let (state, key) = match seen.total {
            0 => (ShotState::Open, STATE_OPEN_KEY),
            _ => (ShotState::Shot, STATE_SHOT_KEY),
        };
        let counts = [seen.today.to_string(), seen.total.to_string()];

        DayShot {
            id: shot.id.clone(),
            number: shot.number.clone(),
            name: shot.name.clone(),
            effect: shot.effect.clone(),
            points: shot.points.clone(),
            takes_today: seen.today,
            takes_total: seen.total,
            takes_text: fill(self.text(TAKES_KEY), &[&counts[0], &counts[1]]),
            state,
            state_text: self.text(key).to_string(),
            hdri: seen.hdri,
        }
    }

    /// The takes of all days that carry the shot `id` by their setup, and the HDRI answer.
    fn seen(&self, id: &str, day: Uuid) -> Seen {
        let sheet = self.sheet();
        let hdri = FieldId::new(HDRI_FIELD);
        let named = |setup: &klappe_datenblatt::SetupAnswers| {
            setup
                .shot
                .v
                .as_ref()
                .is_some_and(|s| s.id.as_deref() == Some(id))
        };

        // Only a setup with a living take on a living day counts, for its HDRI too.
        let mut seen = Seen::default();
        for each in sheet.live_days() {
            for take in sheet.takes_of(each.id) {
                let Some(setup) = sheet.answers_of(take).filter(|s| named(s)) else {
                    continue;
                };
                seen.total += 1;
                if each.id == day {
                    seen.today += 1;
                }
                if setup.values.get(&hdri) == Some(&Value::Bool(true)) {
                    seen.hdri = true;
                }
            }
        }

        seen
    }
}
