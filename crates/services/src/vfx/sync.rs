//! The VFX module's share of the sync: where its device files are, reading one, joining what
//! came in, and this device's file.

use companion_remote::Fetched;
use klappe_datenblatt::{
    device_file, device_yaml, join_projects, merge_projects, read_device, DeviceId, Mark, Sheet,
    DEVICE_FOLDER,
};
use uuid::Uuid;

use crate::error::ServiceError;
use crate::klappe::KlappeLink;
use crate::session::shown_ids;
use crate::session::{Session, Stale};

const DEVICE_EXT: &str = ".yaml";

impl Session {
    /// Merges the sheets of the device files and joins each into the linked project.
    pub(crate) fn take_in(
        &mut self,
        project: Uuid,
        incoming: Vec<Sheet>,
    ) -> Result<(), ServiceError> {
        if incoming.is_empty() {
            return Ok(());
        }
        // Merged first, so the marks of the next edit go above everything that came in.
        let merged = merge_projects(self.stored(), &incoming);
        self.replace_sheets(merged, Stale::Keep)?;

        self.change_stored(|sheets, now| {
            for sheet in &incoming {
                let shown = shown_ids(sheets);
                if shown(sheet.id) != shown(project) {
                    join_projects(sheets, project, sheet.id, now)?;
                }
            }
            Ok(())
        })
    }

    /// This device's file for `project`: the stored projects shown as one with it.
    pub(crate) fn own_bytes(&self, project: Uuid) -> Result<Vec<u8>, ServiceError> {
        let shown = shown_ids(self.stored());
        let group: Vec<Sheet> = self
            .stored()
            .iter()
            .filter(|s| shown(s.id) == shown(project))
            .cloned()
            .collect();

        Ok(device_yaml(&group)?.into_bytes())
    }

    /// The highest mark of the stored projects shown as one with `project`: what a file made
    /// now holds at most.
    pub(crate) fn group_high(&self, project: Uuid) -> Mark {
        let shown = shown_ids(self.stored());

        self.stored()
            .iter()
            .filter(|s| shown(s.id) == shown(project))
            .map(Sheet::high)
            .max()
            .unwrap_or(Mark::ZERO)
    }
}

/// Whether a path below `unterwegs/vfx/` is no device file: only `*.yaml` right there count.
pub(crate) fn skipped(path: &str) -> bool {
    path.contains('/') || !path.ends_with(DEVICE_EXT)
}

pub(crate) fn folder(link: &KlappeLink) -> String {
    format!("{}/{DEVICE_FOLDER}", link.folder)
}

/// The name of a device's file in the folder.
pub(crate) fn own_name(device: DeviceId) -> String {
    device_file(device)
}

pub(crate) fn read(file: &Fetched) -> Result<Vec<Sheet>, ServiceError> {
    let text = std::str::from_utf8(&file.bytes).map_err(|_| ServiceError::NotText)?;
    Ok(read_device(text)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_device_files_right_in_the_folder_are_fetched() {
        assert!(!skipped("0000beef.yaml"));
        for path in [
            "notiz.txt",
            "alt",
            "alt/0000beef.yaml",
            "x.yaml/0000beef.yaml",
        ] {
            assert!(skipped(path), "{path}");
        }
    }

    #[test]
    fn device_file_goes_into_the_projects_unterwegs_vfx() {
        let link = KlappeLink {
            project: Uuid::nil(),
            folder: "Filme/Wartburg.klappe".into(),
        };

        assert_eq!(folder(&link), "Filme/Wartburg.klappe/unterwegs/vfx");
        assert_eq!(
            device_file(klappe_datenblatt::DeviceId::new(0xbeef)),
            "0000beef.yaml"
        );
    }
}
