//! The two lines of information over and under the Sucher's picture, and the person's choice of
//! what stands in them (`prefs.yaml`, of this device).

use klappe_sucher::{Position, Sheet};
use serde::{Deserialize, Serialize};

use super::{Shot, MM};
use crate::error::ServiceError;
use crate::i18n::fill;
use crate::session::Session;

/// Between two parts of a line.
const SEPARATOR: &str = " · ";
const DATE_KEY: &str = "ui.date.day_month";
const FIELD_KEY: &str = "ui.sucher.said.field.";
const DEGREE: &str = "°";
const POINT: &str = ".";
/// The key of the letter for a direction: `n`, `s`, `e` or `w`.
const DIRECTION_KEY: &str = "ui.sucher.said.dir.";
#[cfg(test)]
const DIRECTIONS: [&str; 4] = ["n", "s", "e", "w"];

/// What a part of a line can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BandField {
    Focal,
    Format,
    Frame,
    Lut,
    Time,
    Date,
    Place,
    Project,
    Position,
    Device,
}

impl BandField {
    const ALL: [BandField; 10] = [
        BandField::Focal,
        BandField::Format,
        BandField::Frame,
        BandField::Lut,
        BandField::Time,
        BandField::Date,
        BandField::Place,
        BandField::Project,
        BandField::Position,
        BandField::Device,
    ];

    /// The key QML knows it by.
    pub fn key(self) -> &'static str {
        match self {
            BandField::Focal => "focal",
            BandField::Format => "format",
            BandField::Frame => "frame",
            BandField::Lut => "lut",
            BandField::Time => "time",
            BandField::Date => "date",
            BandField::Place => "place",
            BandField::Project => "project",
            BandField::Position => "position",
            BandField::Device => "device",
        }
    }
}

/// What stands in the top and the bottom line, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bands {
    pub top: Vec<BandField>,
    pub bottom: Vec<BandField>,
}

impl Default for Bands {
    fn default() -> Self {
        Self {
            top: vec![BandField::Focal, BandField::Format, BandField::Time],
            bottom: vec![BandField::Place, BandField::Date],
        }
    }
}

/// The two lines, parts joined by ` · `; a part without a value is left out.
#[derive(Debug, Serialize)]
pub struct BandLines {
    pub top: String,
    pub bottom: String,
}

/// A field to choose, with its name.
#[derive(Debug, Serialize)]
pub struct BandFieldView {
    pub key: &'static str,
    pub name: String,
}

/// The choice now and what there is to choose from.
#[derive(Debug, Serialize)]
pub struct BandFields {
    pub top: Vec<&'static str>,
    pub bottom: Vec<&'static str>,
    pub all: Vec<BandFieldView>,
}

/// The catalogue keys the session names itself, for the catalogue tests.
#[cfg(test)]
pub(crate) fn named_keys() -> Vec<String> {
    let fields = BandField::ALL.map(|f| format!("{FIELD_KEY}{}", f.key()));
    let directions = DIRECTIONS.map(|d| format!("{DIRECTION_KEY}{d}"));

    fields.into_iter().chain(directions).collect()
}

impl Session {
    /// The two lines for a picture about to be kept, by the person's choice.
    pub fn sucher_bands(&self, shot: &Shot) -> Result<BandLines, ServiceError> {
        let sheet = self.sucher_sheet()?;
        let bands = &self.prefs().bands;

        Ok(BandLines {
            top: self.band_line(&bands.top, shot, &sheet),
            bottom: self.band_line(&bands.bottom, shot, &sheet),
        })
    }

    pub fn sucher_band_fields(&self) -> BandFields {
        let bands = &self.prefs().bands;
        let all = BandField::ALL.map(|f| BandFieldView {
            key: f.key(),
            name: self.text(&format!("{FIELD_KEY}{}", f.key())).to_string(),
        });

        BandFields {
            top: bands.top.iter().map(|f| f.key()).collect(),
            bottom: bands.bottom.iter().map(|f| f.key()).collect(),
            all: all.into(),
        }
    }

    /// Saves the choice, JSON as `Bands`; an unknown key is refused.
    pub fn sucher_set_bands(&mut self, json: &str) -> Result<(), ServiceError> {
        let bands: Bands = serde_json::from_str(json)?;
        let next = crate::Prefs {
            bands,
            ..self.prefs().clone()
        };

        self.save_prefs(next)
    }

    fn band_line(&self, fields: &[BandField], shot: &Shot, sheet: &Sheet) -> String {
        let parts: Vec<String> = fields
            .iter()
            .filter_map(|f| self.band_part(*f, shot, sheet))
            .collect();

        parts.join(SEPARATOR)
    }

    fn band_part(&self, field: BandField, shot: &Shot, sheet: &Sheet) -> Option<String> {
        match field {
            BandField::Focal => Some(self.focal_text(shot.focal_mm)),
            BandField::Format => Some(sheet.project_format().name),
            BandField::Frame => shot.frame.map(|f| {
                format!(
                    "{}:{}",
                    self.number_text(f.width),
                    self.number_text(f.height)
                )
            }),
            BandField::Lut => shot.lut.clone(),
            BandField::Time => Some(self.clock_text(self.now())),
            BandField::Date => Some(self.date_text()),
            BandField::Place => {
                let id = shot.place.as_ref()?;

                self.sucher_places()
                    .into_iter()
                    .find(|p| &p.id == id)
                    .map(|p| p.name)
            }
            BandField::Project => Some(self.sheet().project.v.clone()).filter(|n| !n.is_empty()),
            BandField::Position => shot.position.map(|p| self.position_text(p)),
            BandField::Device => Some(self.device_name()).filter(|n| !n.is_empty()),
        }
    }

    /// `50 mm`, `35,5 mm`.
    pub(super) fn focal_text(&self, mm: f64) -> String {
        let tenths = (mm * 10.0).round() / 10.0;

        format!("{} {MM}", self.number_text(tenths))
    }

    fn date_text(&self) -> String {
        let local = self.now().local();

        fill(
            self.text(DATE_KEY),
            &[&local.day().to_string(), &local.month().to_string()],
        )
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
