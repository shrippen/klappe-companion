//! Pictures handed on: a copy in the outbox under a name that says what it is, for the share
//! dialog; the app's own file is called after its id.
//!
//! ```text
//! medien/<id>.jpg ──► outbox/<Projekt>_<Drehort>_<Bild>.jpg    one picture
//!                 └─► outbox/<Projekt>_<Drehort>.zip           01_<Bild>.jpg, 02_... by time
//! ```

use std::path::PathBuf;

use crate::error::ServiceError;
use crate::session::Session;

const PART_SEPARATOR: &str = "_";
const PICTURE_EXT: &str = "jpg";
const ZIP_EXT: &str = "zip";

/// A name as a part of a file name: letters, digits and `-` stay, the rest is one `-`.
fn file_part(name: &str) -> String {
    let words = name.split(|c: char| !c.is_alphanumeric());

    words
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// `Wartburg_Burghof_50-mm` of the parts that say something.
fn file_stem(parts: &[&str]) -> String {
    let said: Vec<String> = parts
        .iter()
        .map(|p| file_part(p))
        .filter(|p| !p.is_empty())
        .collect();

    said.join(PART_SEPARATOR)
}

/// A picture to hand on: its media file and what it is called.
pub(crate) struct Handout {
    pub media: String,
    pub name: String,
}

impl Session {
    /// Copies the picture into the outbox, named after the project, `of` and itself.
    pub(crate) fn hand_out(&self, of: &str, picture: &Handout) -> Result<PathBuf, ServiceError> {
        let bytes = self
            .store()
            .read_media(&picture.media)?
            .ok_or(ServiceError::NoPicture)?;
        let project = self.foot_project().unwrap_or_default();
        let file = format!(
            "{}.{PICTURE_EXT}",
            file_stem(&[&project, of, &picture.name])
        );

        Ok(self.store().put_outbox_new(&file, &bytes)?)
    }

    /// Puts the pictures, the oldest first, into one ZIP in the outbox. One whose file this device
    /// lacks is left out; none at all is an error.
    pub(crate) fn hand_out_all(
        &self,
        of: &str,
        pictures: &[Handout],
    ) -> Result<PathBuf, ServiceError> {
        let mut files = Vec::new();
        for picture in pictures {
            let Some(bytes) = self.store().read_media(&picture.media)? else {
                continue;
            };
            let number = format!("{:02}", files.len() + 1);
            let name = file_stem(&[&number, &picture.name]);
            files.push((format!("{name}.{PICTURE_EXT}"), bytes));
        }
        if files.is_empty() {
            return Err(ServiceError::NoPicture);
        }

        let entries: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        let zip = klappe_export::zip_files(&entries)?;
        let project = self.foot_project().unwrap_or_default();
        let file = format!("{}.{ZIP_EXT}", file_stem(&[&project, of]));

        Ok(self.store().put_outbox_new(&file, &zip)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_safe_in_every_file_system() {
        assert_eq!(
            file_stem(&["Burg: Teil 2", "", "Tor/Süd", "50 mm"]),
            "Burg-Teil-2_Tor-Süd_50-mm"
        );
        assert_eq!(file_stem(&["..", "/"]), "");
    }
}
