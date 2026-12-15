//! The VFX module's share of the sync: where its device files are, reading one, joining what
//! came in, and this device's file.

use klappe_datenblatt::{
    device_file, device_yaml, merge_sheets, read_device, DeviceId, Entity, Mark, Sheet,
    DEVICE_FOLDER,
};
use klappe_remote::Fetched;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::klappe::KlappeLink;
use crate::session::Session;
use crate::sync_media::{MediaPlan, MediaRef};
use crate::vfx::{VfxDoc, MEDIA_MAX_BYTES};

impl Session {
    /// Merges the sheets of the device files into the linked project: the folder is the project
    /// (E-27). Another project here that holds one of them, from a backup, is the same one and is
    /// joined.
    pub(crate) fn take_in(
        &mut self,
        project: Uuid,
        incoming: Vec<Sheet>,
    ) -> Result<(), ServiceError> {
        if incoming.is_empty() {
            return Ok(());
        }

        let came = |sheet: &Sheet| incoming.iter().any(|s| s.id == sheet.id);
        let same: Vec<Uuid> = self
            .living()
            .map(|(p, _)| p.id)
            .filter(|id| *id != self.project_root(project) && self.parts(*id).iter().any(came))
            .collect();
        for id in same {
            self.join_heads(project, id)?;
        }

        let root = self.project_root(project);
        let next = VfxDoc::new(merge_sheets(self.parts(root), &incoming));
        let high = next.high();

        self.save_sheets(root, next, high)
    }

    /// This device's file for `project`.
    pub(crate) fn own_bytes(&self, project: Uuid) -> Result<Vec<u8>, ServiceError> {
        Ok(device_yaml(self.parts(project))?.into_bytes())
    }

    /// The media files of `project`: this device's
    /// not deleted ones to upload, and to fetch the media that read as living in the joined
    /// view (`media_of`: not deleted, owner not deleted), by whose file they are. `others` holds
    /// this device's own media too, for the case that their file is gone from the device (removed
    /// by the purge of LF-63, the medium restored since): they come back from the device's own
    /// folder on the server.
    pub(crate) fn media_plan(&self, link: &KlappeLink) -> MediaPlan {
        let mut plan = MediaPlan::new(&folder(link), MEDIA_MAX_BYTES);

        let group = self.parts(link.project).iter();
        for media in group.flat_map(|s| &s.media).filter(|m| !m.is_deleted()) {
            if media.born.device() == self.device() {
                plan.mine.push(super::media::file_name(media));
            }
        }

        let Some(sheet) = self.sheet_of(self.project_root(link.project)) else {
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

    /// The highest mark of the sheets of `project`: what a file made now holds at most.
    pub(crate) fn sheets_high(&self, project: Uuid) -> Mark {
        let marks = self.parts(project).iter().map(Sheet::high);

        marks.max().unwrap_or(Mark::ZERO)
    }
}

pub(crate) fn folder(link: &KlappeLink) -> String {
    format!("{}/{DEVICE_FOLDER}", link.folder)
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
