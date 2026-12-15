//! Export of a day: the VFX pipeline's ZIP.

use std::path::PathBuf;

use klappe_datenblatt::{day_zip, day_zip_stem, Media};
use serde::Serialize;
use uuid::Uuid;

use super::media::file_name;
use super::views::OpenItem;
use crate::error::ServiceError;
use crate::session::Session;

const ZIP_EXT: &str = "zip";

/// A finished export: the file in the outbox and what is still open (LF-60).
#[derive(Debug, Serialize)]
pub struct Export {
    pub path: PathBuf,
    pub gaps: Vec<OpenItem>,
}

impl Session {
    /// Writes the day's ZIP (LF-60, with the PDF of LF-62) into the outbox as `<Projekt>_<Drehtag>_<HHMM>.zip`; a name in use (same minute) gets `-2`, ...
    pub fn export_day(&self, day: Uuid) -> Result<Export, ServiceError> {
        let sheet = self.sheet();
        let read = |media: &Media| {
            let name = file_name(media);
            self.store().read_media(&name).ok().flatten()
        };
        let pdf = self.day_pdf(day)?;
        let zip = day_zip(self.project_name(), sheet, day, &read, Some(&pdf))?;
        let stem = day_zip_stem(self.project_name(), sheet.day(day)?);
        let at = self.now().local();
        let name = format!("{stem}_{:02}{:02}.{ZIP_EXT}", at.hour(), at.minute());
        let path = self.store().put_outbox_new(&name, &zip.bytes)?;

        let mut gaps = self.open_items(day)?;
        gaps.extend(self.missing_media(&zip.missing));

        Ok(Export { path, gaps })
    }
}
