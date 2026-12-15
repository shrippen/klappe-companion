//! The line under a Sucher's still, and the person's choice of what stands in it (`prefs.yaml`,
//! of this device). The focal length always does: it is what a still is for.

use klappe_sucher::{Position, Sheet};
use serde::{Deserialize, Serialize};

use super::{Shot, MM};
use crate::error::ServiceError;
use crate::foot::{Foot, SEPARATOR};
use crate::session::Session;

const FIELD_KEY: &str = "ui.sucher.said.field.";
const DEGREE: &str = "°";
const POINT: &str = ".";
/// The key of the letter for a direction: `n`, `s`, `e` or `w`.
const DIRECTION_KEY: &str = "ui.sucher.said.dir.";
#[cfg(test)]
const DIRECTIONS: [&str; 4] = ["n", "s", "e", "w"];

/// What the line can show beside the focal length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FootField {
    Format,
    Frame,
    Lut,
    Place,
    Project,
    Date,
    Time,
    Position,
    Device,
}

impl FootField {
    const ALL: [FootField; 9] = [
        FootField::Format,
        FootField::Frame,
        FootField::Lut,
        FootField::Place,
        FootField::Project,
        FootField::Date,
        FootField::Time,
        FootField::Position,
        FootField::Device,
    ];

    /// The key QML knows it by.
    pub fn key(self) -> &'static str {
        match self {
            FootField::Format => "format",
            FootField::Frame => "frame",
            FootField::Lut => "lut",
            FootField::Place => "place",
            FootField::Project => "project",
            FootField::Date => "date",
            FootField::Time => "time",
            FootField::Position => "position",
            FootField::Device => "device",
        }
    }
}

/// What stands in the line; where each stands is the line's own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FootFields(pub Vec<FootField>);

impl Default for FootFields {
    /// All but the position, which tells a stranger where the place is, and the device.
    fn default() -> Self {
        Self(FootField::ALL[..7].to_vec())
    }
}

/// A field to choose, with its name.
#[derive(Debug, Serialize)]
pub struct FootFieldView {
    pub key: &'static str,
    pub name: String,
    pub shown: bool,
}

/// The catalogue keys the session names itself, for the catalogue tests.
#[cfg(test)]
pub(crate) fn named_keys() -> Vec<String> {
    let fields = FootField::ALL.map(|f| format!("{FIELD_KEY}{}", f.key()));
    let directions = DIRECTIONS.map(|d| format!("{DIRECTION_KEY}{d}"));

    fields.into_iter().chain(directions).collect()
}

impl Session {
    /// The line for a picture about to be kept, by the person's choice.
    pub fn sucher_foot(&self, shot: &Shot) -> Result<Foot, ServiceError> {
        let sheet = self.sucher_sheet()?;
        let line = |fields: &[FootField]| self.foot_line(fields, shot, &sheet);

        Ok(Foot {
            title: self.focal_text(shot.focal_mm),
            sub: line(&[FootField::Format, FootField::Device]),
            more: line(&[FootField::Frame, FootField::Lut]),
            place: line(&[FootField::Place, FootField::Project]),
            when: line(&[FootField::Date, FootField::Time, FootField::Position]),
        })
    }

    pub fn sucher_foot_fields(&self) -> Vec<FootFieldView> {
        let shown = &self.prefs().foot.0;
        let view = |f: FootField| FootFieldView {
            key: f.key(),
            name: self.text(&format!("{FIELD_KEY}{}", f.key())).to_string(),
            shown: shown.contains(&f),
        };

        FootField::ALL.map(view).into()
    }

    /// Saves the choice, a JSON list of keys; an unknown key is refused.
    pub fn sucher_set_foot(&mut self, json: &str) -> Result<(), ServiceError> {
        let next = crate::Prefs {
            foot: serde_json::from_str(json)?,
            ..self.prefs().clone()
        };

        self.save_prefs(next)
    }

    /// The fields chosen of `fields` that have a value.
    fn foot_line(&self, fields: &[FootField], shot: &Shot, sheet: &Sheet) -> String {
        let shown = &self.prefs().foot.0;
        let parts: Vec<String> = fields
            .iter()
            .filter(|f| shown.contains(f))
            .filter_map(|f| self.foot_part(*f, shot, sheet))
            .collect();

        parts.join(SEPARATOR)
    }

    fn foot_part(&self, field: FootField, shot: &Shot, sheet: &Sheet) -> Option<String> {
        match field {
            FootField::Format => Some(sheet.project_format().name),
            FootField::Frame => shot.frame.map(|f| {
                format!(
                    "{} : {}",
                    self.number_text(f.width),
                    self.number_text(f.height)
                )
            }),
            FootField::Lut => shot.lut.clone(),
            FootField::Time => Some(self.foot_time()),
            FootField::Date => Some(self.foot_date()),
            FootField::Place => {
                let id = shot.place.as_ref()?;

                self.sucher_places()
                    .into_iter()
                    .find(|p| &p.id == id)
                    .map(|p| p.name)
            }
            FootField::Project => self.foot_project(),
            FootField::Position => shot.position.map(|p| self.position_text(p)),
            FootField::Device => Some(self.device_name()).filter(|n| !n.is_empty()),
        }
    }

    /// `50 mm`, `35,5 mm`.
    pub(super) fn focal_text(&self, mm: f64) -> String {
        let tenths = (mm * 10.0).round() / 10.0;

        format!("{} {MM}", self.number_text(tenths))
    }

    /// `50,97° N 10,30° O`.
    fn position_text(&self, position: Position) -> String {
        let part = |degrees: f64, plus: &str, minus: &str| {
            let direction = if degrees >= 0.0 { plus } else { minus };
            let key = format!("{DIRECTION_KEY}{direction}");
            let letter = self.text(&key);
            let number = format!("{:.2}", degrees.abs()).replace(POINT, self.decimal_sign());

            format!("{number}{DEGREE} {letter}")
        };

        format!(
            "{} {}",
            part(position.lat, "n", "s"),
            part(position.lon, "e", "w")
        )
    }
}
