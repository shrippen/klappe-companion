//! The VFX module's share of the sync: where its device files are, reading one, joining what
//! came in, and this device's file.

use klappe_datenblatt::{
    device_file, device_yaml, join_projects, merge_projects, read_device, DeviceId, Entity, Mark,
    Sheet, DEVICE_FOLDER,
};
use klappe_remote::Fetched;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::klappe::KlappeLink;
use crate::session::shown_ids;
use crate::session::{Session, Stale};

const DEVICE_EXT: &str = ".yaml";
/// Below `unterwegs/vfx/`: `medien/<device>/<id>.<ext>`.
const MEDIA_FOLDER: &str = "medien";

/// A living medium of another device: whose file it is, and its file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MediaRef {
    pub(crate) device: DeviceId,
    pub(crate) name: String,
}

/// The files of the living media of a project: this device's to upload, the others' to fetch.
/// `others` holds this device's own media too, for the case that their file is gone from the
/// device (removed by the purge of LF-63, the medium restored since): they come back from
/// the device's own folder on the server.
#[derive(Debug, Default)]
pub(crate) struct MediaPlan {
    pub(crate) mine: Vec<String>,
    pub(crate) others: Vec<MediaRef>,
}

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

    /// The media files of the stored projects shown as one with `project`: this device's
    /// not deleted ones to upload, and to fetch the media that read as living in the joined
    /// view (`media_of`: not deleted, owner not deleted), by whose file they are.
    pub(crate) fn media_plan(&self, project: Uuid) -> MediaPlan {
        let shown = shown_ids(self.stored());
        let mut plan = MediaPlan::default();

        let group = self
            .stored()
            .iter()
            .filter(|s| shown(s.id) == shown(project));
        for media in group.flat_map(|s| &s.media).filter(|m| !m.is_deleted()) {
            if media.born.device() == self.device() {
                plan.mine.push(super::media::file_name(media));
            }
        }

        let root = shown(project);
        let Some(sheet) = self.view().iter().find(|s| s.id == root) else {
            return plan;
        };
        let owners = sheet
            .takes
            .iter()
            .map(|t| t.id)
            .chain(sheet.splats.iter().map(|s| s.id));
        for owner in owners {
            for media in sheet.media_of(owner) {
                let device = media.born.device();
                let name = super::media::file_name(media);
                plan.others.push(MediaRef { device, name });
            }
        }

        plan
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

/// The folder of the media files of `device`.
pub(crate) fn media_folder(link: &KlappeLink, device: DeviceId) -> String {
    format!("{}/{MEDIA_FOLDER}/{device}", folder(link))
}

/// The name of a device's file in the folder.
pub(crate) fn own_name(device: DeviceId) -> String {
    device_file(device)
}

fn read(file: &Fetched) -> Result<Vec<Sheet>, ServiceError> {
    let text = std::str::from_utf8(&file.bytes).map_err(|_| ServiceError::NotText)?;
    Ok(read_device(text)?)
}

/// The device files read for the merge, and what was left alone.
pub(crate) struct Incoming {
    pub(crate) sheets: Vec<Sheet>,
    /// Files of other devices read.
    pub(crate) devices: usize,
    /// Files left alone: Git conflict markers, a newer schema, unreadable.
    pub(crate) refused: Vec<String>,
    /// False when this device's own file came back but could not be read.
    pub(crate) own_ok: bool,
}

/// Reads every fetched device file; `own` is the path of this device's.
pub(crate) fn read_all(files: Vec<Fetched>, own: &str) -> Incoming {
    let mut incoming = Incoming {
        sheets: Vec::new(),
        devices: 0,
        refused: Vec::new(),
        own_ok: true,
    };

    for file in files {
        match read(&file) {
            Ok(sheets) => incoming.sheets.extend(sheets),
            Err(e) => {
                eprintln!("device file {} left alone: {e}", file.path);
                incoming.own_ok &= file.path != own;
                incoming.refused.push(file.path);
                continue;
            }
        }
        if file.path != own {
            incoming.devices += 1;
        }
    }

    incoming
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
