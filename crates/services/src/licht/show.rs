//! What the light pages show, worded.

use companion_licht::{
    self as licht, Check, KeyState, Measurement, Picture, Response, Spot, Wall, TOLERANCE,
};
use serde::Serialize;
use uuid::Uuid;

use crate::clock::stamp_at;
use crate::error::ServiceError;
use crate::i18n::fill;
use crate::session::Session;

#[cfg(test)]
use super::picture::NAME_KEY;
use super::CM_PER_M;

/// Names of the thirds of the picture, row by row.
const SPOT_KEYS: [&str; 9] = [
    "ui.light.said.spot.top_left",
    "ui.light.said.spot.top",
    "ui.light.said.spot.top_right",
    "ui.light.said.spot.left",
    "ui.light.said.spot.middle",
    "ui.light.said.spot.right",
    "ui.light.said.spot.bottom_left",
    "ui.light.said.spot.bottom",
    "ui.light.said.spot.bottom_right",
];
const TOO_DARK_KEY: &str = "ui.light.said.too_dark";
const TOO_BRIGHT_KEY: &str = "ui.light.said.too_bright";
const UNSEEN_KEY: &str = "ui.light.said.unseen";
const UNSURE_KEY: &str = "ui.light.said.unsure";
const CLIPPED_KEY: &str = "ui.light.said.clipped";
const NO_SCREEN_KEY: &str = "ui.light.said.no_screen";
const SETUP_KEY: &str = "ui.light.said.setup";
const METRES_KEY: &str = "ui.light.said.metres";
const NEAR_KEY: &str = "ui.light.said.near";
const CARD_AT_KEY: &str = "ui.light.said.card_at";
const KEY_KEYS: [&str; 3] = [
    "ui.light.said.key_dark",
    "ui.light.said.key_good",
    "ui.light.said.key_bright",
];
const BENT_KEY: &str = "ui.light.said.bent";
const USELESS_KEY: &str = "ui.light.said.useless";
/// `ui.light.said.check.<check>` names a check.
const CHECK_PREFIX: &str = "ui.light.said.check.";

/// How a value stands, for the page's colour; the word is always beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    Good,
    Check,
}

/// One frame measured.
#[derive(Debug, Serialize)]
pub struct LightView {
    /// Per cell the stops from the middle of the wall; null: not wall.
    pub stops: Vec<Option<f64>>,
    pub columns: usize,
    /// Within this of the middle, in stops, the wall is even.
    pub tolerance: f64,
    /// Per column `{low, mid, high}` or null.
    pub profile: Vec<Option<licht::Column>>,
    /// `84 %`.
    pub even: String,
    pub even_tier: Tier,
    /// `-0,9 bis +0,4`.
    pub low: String,
    pub high: String,
    /// The wall against the card (`−0,7`), empty without a card.
    pub key: String,
    pub key_tier: Tier,
    /// What is off and where, the worst first; empty when all is well.
    pub notes: Vec<String>,
}

/// The camera's answer to the check of its exposure.
#[derive(Debug, Serialize)]
pub struct ResponseView {
    /// Measuring makes sense.
    pub usable: bool,
    /// What the person must know; empty when a stop reads as a stop.
    pub note: String,
}

#[derive(Debug, Serialize)]
pub struct CheckView {
    pub id: String,
    pub name: String,
    pub done: bool,
}

/// What the list holds: a wall measured or a picture of the monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kept {
    Wall,
    Picture,
}

/// A kept measurement or picture in the list.
#[derive(Debug, Serialize)]
pub struct LightItem {
    pub id: Uuid,
    pub kind: Kept,
    pub name: String,
    pub time_text: String,
    /// A wall's share that is even (`84 %`); how a picture's view was set.
    pub said: String,
    pub tier: Tier,
    /// Where the picture is on this device; none without one.
    pub picture: Option<String>,
}

/// The module's first page: the setup and what was kept, the newest first.
#[derive(Debug, Serialize)]
pub struct LightHome {
    /// The distance in metres as typed (`2,4`), empty for none.
    pub distance: String,
    /// What is wrong with it, empty for nothing.
    pub distance_note: String,
    /// `Graukarte gemessen 14:20`, empty without one.
    pub card: String,
    pub checks: Vec<CheckView>,
    pub done: usize,
    /// The checks are to be asked once the wall is kept: one time in a setup.
    pub asks: bool,
    pub items: Vec<LightItem>,
}

/// One kept measurement.
#[derive(Debug, Serialize)]
pub struct MeasurementView {
    pub id: Uuid,
    pub name: String,
    pub time_text: String,
    pub stops: Vec<Option<f64>>,
    pub columns: usize,
    /// Within this of the middle, in stops, the wall is even.
    pub tolerance: f64,
    pub even: String,
    pub even_tier: Tier,
    pub low: String,
    pub high: String,
    pub key: String,
    pub key_tier: Tier,
    pub key_note: String,
    /// Why the numbers are not to be trusted, empty when they are.
    pub unsure_note: String,
    pub distance: String,
    pub distance_tier: Tier,
    pub checks: Vec<CheckView>,
    /// Where the picture is on this device; none without one.
    pub picture: Option<String>,
    /// The picture shows the wall's colours beside the photo.
    pub pair: bool,
}

/// Every key this file names, for the catalogue tests.
#[cfg(test)]
pub(crate) fn named_keys() -> Vec<String> {
    let single = [
        TOO_DARK_KEY,
        TOO_BRIGHT_KEY,
        UNSEEN_KEY,
        UNSURE_KEY,
        CLIPPED_KEY,
        NO_SCREEN_KEY,
        SETUP_KEY,
        NAME_KEY,
        METRES_KEY,
        NEAR_KEY,
        CARD_AT_KEY,
        BENT_KEY,
        USELESS_KEY,
    ];

    single
        .into_iter()
        .chain(SPOT_KEYS)
        .chain(KEY_KEYS)
        .map(str::to_string)
        .chain(licht::CHECKS.map(|c| format!("{CHECK_PREFIX}{c}")))
        .chain(super::templates::named_keys())
        .collect()
}

/// The checks as they were when the wall was kept.
fn kept_list(wall: &Measurement) -> Vec<Check> {
    if wall.check_list.is_empty() {
        return licht::standard_checks();
    }

    wall.check_list.clone()
}

fn tier(good: bool) -> Tier {
    if good {
        Tier::Good
    } else {
        Tier::Check
    }
}

/// An unsure number is never called good.
fn even_tier(even: f64, unsure: bool) -> Tier {
    tier(licht::is_even(even, unsure))
}

fn hundredth(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

impl Session {
    /// Stops with their sign, to a tenth: `+0,4`, `−0,7`, `0,0`.
    fn stops_text(&self, stops: f64) -> String {
        let tenth = (stops * 10.0).round() / 10.0;
        let sign = match tenth {
            t if t > 0.0 => "+",
            t if t < 0.0 => "−",
            _ => "",
        };

        format!("{sign}{:.1}", tenth.abs()).replace('.', self.decimal_sign())
    }

    pub(super) fn share_text(share: f64) -> String {
        // Rounded down: "100 %" only when all of it is even.
        format!("{} %", (share * 100.0 + 1e-6).floor())
    }

    fn metres_text(&self, cm: u32) -> String {
        self.number_text(f64::from(cm) / CM_PER_M)
    }

    /// `2,4 m`.
    pub(super) fn wall_distance(&self, cm: u32) -> String {
        fill(self.text(METRES_KEY), &[&self.metres_text(cm)])
    }

    fn spot_place(&self, spot: &Spot) -> &str {
        let place = SPOT_KEYS.get(spot.row * 3 + spot.column).copied();

        self.text(place.unwrap_or_default())
    }

    fn spot_note(&self, places: &str, stops: f64, key: &str) -> String {
        let stops = format!("{:.1}", stops.abs()).replace('.', self.decimal_sign());

        fill(self.text(key), &[places, &stops])
    }

    /// The word for the wall against the card, and whether it is in the target.
    fn key_note(&self, key: f64) -> (Tier, String) {
        let (tier, text) = match licht::key_state(key) {
            KeyState::Dark => (Tier::Check, KEY_KEYS[0]),
            KeyState::Good => (Tier::Good, KEY_KEYS[1]),
            KeyState::Bright => (Tier::Check, KEY_KEYS[2]),
        };

        (tier, self.text(text).to_string())
    }

    pub(super) fn response_view(&self, response: Response) -> ResponseView {
        let (usable, key) = match response {
            Response::Straight { .. } => (true, ""),
            Response::Bent { .. } => (true, BENT_KEY),
            Response::Useless => (false, USELESS_KEY),
        };

        ResponseView {
            usable,
            note: match key {
                "" => String::new(),
                key => self.text(key).to_string(),
            },
        }
    }

    pub(super) fn light_view(&self, wall: &Wall) -> LightView {
        let key = self.light.book.setup.card.map(|c| c.key(wall));
        let (key_tier, key_note) = key.map_or((Tier::Check, String::new()), |k| self.key_note(k));

        let mut notes = Vec::new();
        if wall.screen.is_none() {
            notes.push(self.text(NO_SCREEN_KEY).to_string());
        }
        // One clipped cell may be a pin or a reflection.
        if licht::is_clipped(wall.clipped) {
            notes.push(self.text(CLIPPED_KEY).to_string());
        }
        let dark = wall.dark_spot.map(|s| (s, TOO_DARK_KEY));
        let bright = wall.bright_spot.map(|s| (s, TOO_BRIGHT_KEY));
        let mut spots: Vec<(Spot, &str)> = dark.into_iter().chain(bright).collect();
        spots.sort_by(|a, b| b.0.stops.abs().total_cmp(&a.0.stops.abs()));
        let note = |(s, key): &(Spot, &str)| self.spot_note(self.spot_place(s), s.stops, key);
        notes.extend(spots.iter().map(note));
        if let Some(first) = wall.unseen.first() {
            let places: Vec<&str> = wall.unseen.iter().map(|s| self.spot_place(s)).collect();
            notes.push(self.spot_note(&places.join(", "), first.stops, UNSEEN_KEY));
        }
        if key.is_some() && key_tier != Tier::Good {
            notes.push(key_note);
        }

        LightView {
            stops: wall.stops.iter().map(|s| s.map(hundredth)).collect(),
            columns: wall.columns,
            tolerance: TOLERANCE,
            profile: wall.profile.clone(),
            even: Self::share_text(wall.even),
            even_tier: even_tier(wall.even, wall.unsure),
            low: self.stops_text(wall.low),
            high: self.stops_text(wall.high),
            key: key.map(|k| self.stops_text(k)).unwrap_or_default(),
            key_tier,
            notes,
        }
    }

    /// The checks of `list` with their names, `done` ticked.
    pub(super) fn check_views(&self, list: Vec<Check>, done: &[String]) -> Vec<CheckView> {
        list.into_iter()
            .map(|check| CheckView {
                name: if check.name.is_empty() {
                    self.text(&format!("{CHECK_PREFIX}{}", check.id))
                        .to_string()
                } else {
                    check.name
                },
                done: done.contains(&check.id),
                id: check.id,
            })
            .collect()
    }

    pub(super) fn light_time(&self, at_secs: i64) -> String {
        self.when_stamp(stamp_at(at_secs, self.offset_at(at_secs)))
    }

    /// The name of the next measurement: "Setup 3" after two; a number is not used twice.
    pub(super) fn next_light_name(&self) -> String {
        let taken = |name: &str| self.light.book.measurements.iter().any(|m| m.name == name);
        let mut number = self.light.book.measurements.len() + 1;
        loop {
            let name = fill(self.text(SETUP_KEY), &[&number.to_string()]);
            if !taken(&name) {
                return name;
            }
            number += 1;
        }
    }

    pub fn light_home(&self) -> LightHome {
        let setup = &self.light.book.setup;
        let near = setup.distance_cm.is_some_and(licht::too_near);
        let wall = |m: &Measurement| LightItem {
            id: m.id,
            kind: Kept::Wall,
            name: m.name.clone(),
            time_text: self.light_time(m.at.as_second()),
            said: Self::share_text(m.even),
            tier: even_tier(m.even, m.unsure),
            picture: m.picture.as_deref().and_then(|f| self.light_file(f)),
        };
        let picture = |p: &Picture| LightItem {
            id: p.id,
            kind: Kept::Picture,
            name: p.name.clone(),
            time_text: self.light_time(p.at.as_second()),
            said: p.said.clone(),
            tier: Tier::Good,
            picture: self.light_file(&p.file),
        };
        let book = &self.light.book;
        let walls = book.measurements.iter().map(|m| (m.at, wall(m)));
        let pictures = book.pictures.iter().map(|p| (p.at, picture(p)));
        let mut items: Vec<_> = walls.chain(pictures).collect();
        // The newest first, also of two in one second.
        items.reverse();
        items.sort_by_key(|(at, _)| std::cmp::Reverse(*at));

        let project = self.current();

        LightHome {
            distance: setup
                .distance_cm
                .map(|cm| self.metres_text(cm))
                .unwrap_or_default(),
            distance_note: if near {
                self.text(NEAR_KEY).to_string()
            } else {
                String::new()
            },
            card: setup
                .card
                .map(|c| {
                    fill(
                        self.text(CARD_AT_KEY),
                        &[&self.light_time(c.at.as_second())],
                    )
                })
                .unwrap_or_default(),
            checks: self.check_views(self.light.book.checks(project), &setup.checks),
            done: self.light.book.checks_done(project),
            asks: self.light.book.asks(project),
            items: items.into_iter().map(|(_, item)| item).collect(),
        }
    }

    pub fn light_measurement(&self, id: Uuid) -> Result<MeasurementView, ServiceError> {
        let m = self.light.book.measurement(id)?;
        let (key_tier, key_note) = m
            .key
            .map_or((Tier::Check, String::new()), |k| self.key_note(k));
        let picture = match &m.picture {
            Some(file) => self.store().media_path(file)?,
            None => None,
        };

        Ok(MeasurementView {
            id,
            name: m.name.clone(),
            time_text: self.light_time(m.at.as_second()),
            stops: m.stops.clone(),
            columns: m.columns,
            tolerance: TOLERANCE,
            even: Self::share_text(m.even),
            even_tier: even_tier(m.even, m.unsure),
            low: self.stops_text(m.low),
            high: self.stops_text(m.high),
            key: m.key.map(|k| self.stops_text(k)).unwrap_or_default(),
            key_tier,
            key_note,
            unsure_note: if m.unsure {
                self.text(UNSURE_KEY).to_string()
            } else {
                String::new()
            },
            distance: m
                .distance_cm
                .map(|cm| self.wall_distance(cm))
                .unwrap_or_default(),
            distance_tier: tier(!m.distance_cm.is_some_and(licht::too_near)),
            checks: self.check_views(kept_list(m), &m.checks),
            picture: picture.map(|p| p.to_string_lossy().into_owned()),
            pair: m.pair,
        })
    }
}
