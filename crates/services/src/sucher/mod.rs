//! The Sucher's part of the session: the stills of a project and its camera format. Each project
//! has its own document (`sucher-<project id>.yaml`); Klappe's `klappe-sucher` holds the data and
//! its rules. Every device of the project gets them through the sync; a backup holds their entries.
//!
//! ```text
//! page ─ file in the outbox ─► sucher_keep ─► <data>/medien/<id>.jpg  (store)
//!                                          └► still in sucher-<project>.yaml, saved at once
//! ```

mod foot;
mod klappe;
mod lenses;
mod look;
mod share;
mod show;
mod sync;
mod trash;

use klappe_datenblatt::Mark;
use klappe_sucher::{merge, Format, Frame, NewStill, Now, Position, Sheet, SCHEMA};
use serde_norway::Value;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::project_file::ProjectFile;
use crate::session::Session;
use crate::trash::Removed;
use foot::FootField;

pub use lenses::{parse_focal, FinderLenses, LensKind};
pub use look::FinderLook;
pub use trash::Kind;

#[cfg(test)]
pub(crate) use foot::named_keys;

const MM: &str = "mm";
const PICTURE_EXT: &str = "jpg";

impl ProjectFile for Sheet {
    const PREFIX: &'static str = "sucher-";

    fn from_doc(doc: Value) -> Result<Self, ServiceError> {
        let schema = doc.get("schema").and_then(Value::as_u64).unwrap_or(0);
        if schema > u64::from(SCHEMA) {
            return Err(ServiceError::NewerFile {
                doc: "sucher",
                schema: u32::try_from(schema).unwrap_or(u32::MAX),
            });
        }

        Ok(serde_norway::from_value(doc)?)
    }

    fn high(&self) -> Mark {
        let stills = self
            .stills
            .iter()
            .flat_map(|s| [s.born, s.deleted.at, s.place.at, s.name.at, s.note.at]);
        let format = self.format.as_ref().map(|f| f.at);

        stills.chain(format).max().unwrap_or(Mark::ZERO)
    }

    fn joined(self, other: Self) -> Self {
        merge(&[self, other])
    }
}

/// What the finder shows when a picture is kept, and what the line under it is made of.
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub focal_mm: f64,
    pub frame: Option<Frame>,
    pub lut: Option<String>,
    pub place: Option<String>,
    pub position: Option<Position>,
}

impl Shot {
    /// From what QML hands over: no frame while `frame_w` is not above 0, no LUT or place while
    /// empty, no position while a coordinate is not a number.
    pub fn from_parts(
        focal_mm: f64,
        (frame_w, frame_h): (f64, f64),
        lut: &str,
        place: &str,
        (lat, lon): (f64, f64),
    ) -> Self {
        let place = (!place.is_empty()).then(|| place.to_string());

        Self {
            focal_mm,
            frame: (frame_w > 0.0).then_some(Frame {
                width: frame_w,
                height: frame_h,
            }),
            lut: (!lut.is_empty()).then(|| lut.to_string()),
            place,
            position: (!lat.is_nan() && !lon.is_nan()).then_some(Position { lat, lon }),
        }
    }
}

impl Session {
    /// Whether a project is open: without one there is no Sucher.
    pub fn sucher_has_project(&self) -> bool {
        self.current().is_some()
    }

    /// The open project's sheet; an empty one without a project or a document.
    pub(super) fn sucher_sheet(&self) -> Result<Sheet, ServiceError> {
        match self.current() {
            Some(project) => self.project_file(project),
            None => Ok(Sheet::default()),
        }
    }

    /// The stills follow a project joined into an older one.
    pub(crate) fn join_stills(&mut self, root: impl Fn(Uuid) -> Uuid) {
        self.join_project_files::<Sheet>(root);
    }

    /// Runs `change` on the project's sheet and saves it; nothing is kept when it fails.
    fn edit_sucher<T>(
        &mut self,
        change: impl FnOnce(&mut Sheet, Now) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let project = self.current().ok_or(ServiceError::NoSucherProject)?;

        self.edit_project_file(project, change)
    }

    /// Keeps the picture `file` of the outbox as a still taken now, in the project's format.
    pub fn sucher_keep(&mut self, file: &str, mut shot: Shot) -> Result<Uuid, ServiceError> {
        // The position goes to the project's other devices: only where the person chose to show it.
        if !self.finder_prefs().foot.0.contains(&FootField::Position) {
            shot.position = None;
        }

        self.keeping(file, |s, keeping| {
            s.edit_sucher(|sheet, now| {
                let format = sheet.project_format();
                let id = sheet.add_still(new_still(shot, format, now), now)?;
                keeping.file(&picture_name(id))?;

                Ok(id)
            })
        })
    }

    /// Assigns the still to a location; `None` takes it away.
    pub fn sucher_set_place(
        &mut self,
        id: Uuid,
        place: Option<String>,
    ) -> Result<(), ServiceError> {
        self.edit_sucher(|sheet, now| Ok(sheet.set_place(id, place, now)?))
    }

    pub fn sucher_set_name(&mut self, id: Uuid, name: &str) -> Result<(), ServiceError> {
        self.edit_sucher(|sheet, now| Ok(sheet.set_name(id, name.trim(), now)?))
    }

    pub fn sucher_set_note(&mut self, id: Uuid, note: &str) -> Result<(), ServiceError> {
        self.edit_sucher(|sheet, now| Ok(sheet.set_note(id, note.trim(), now)?))
    }

    /// Moves the still to the trash; its file stays.
    pub fn sucher_remove(&mut self, id: Uuid) -> Result<Removed, ServiceError> {
        let project = self.current().ok_or(ServiceError::NoSucherProject)?;
        self.edit_sucher(|sheet, now| Ok(sheet.delete_still(id, now)?))?;
        self.record_deletions();

        Ok(Removed {
            project,
            kind: Kind::Still.into(),
            key: id.to_string(),
        })
    }

    /// Sets the project's camera format, the size of its image area in mm.
    pub fn sucher_set_format(
        &mut self,
        name: &str,
        width_mm: f64,
        height_mm: f64,
    ) -> Result<(), ServiceError> {
        let format = Format {
            name: name.trim().to_string(),
            width_mm,
            height_mm,
        };

        self.edit_sucher(|sheet, now| Ok(sheet.set_format(format, now)?))
    }
}

/// The name of a still's picture: `<id>.jpg`.
pub(crate) fn picture_name(id: Uuid) -> String {
    format!("{id}.{PICTURE_EXT}")
}

fn new_still(shot: Shot, format: Format, now: Now) -> NewStill {
    NewStill {
        taken: now.stamp,
        focal_mm: shot.focal_mm,
        format,
        frame: shot.frame,
        lut: shot.lut,
        position: shot.position,
        place: shot.place,
        name: String::new(),
        note: String::new(),
    }
}
