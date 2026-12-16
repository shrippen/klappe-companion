//! The Sucher's share of the sync (E-30): the stills and the camera format of the linked project,
//! joined from every device's file in `unterwegs/sucher/`, and the pictures of the stills.

use klappe_sucher::{device_yaml, read_device, Entity, Sheet, DEVICE_FOLDER};

use super::picture_name;
use crate::error::ServiceError;
use crate::klappe::KlappeLink;
use crate::session::Session;
use crate::shared_file::{folder, SharedFile};
use crate::sync_media::{MediaPlan, MediaRef};

/// Far above a still, which has about the size of a phone's screen: only keeps a wrong file out.
const PICTURE_MAX_BYTES: u64 = 40 * 1024 * 1024;

impl SharedFile for Sheet {
    const FOLDER: &'static str = DEVICE_FOLDER;

    fn read(text: &str) -> Result<Self, ServiceError> {
        Ok(read_device(text)?)
    }

    fn write(&self) -> Result<String, ServiceError> {
        Ok(device_yaml(self)?)
    }
}

impl Session {
    /// The pictures of the living stills: each lies in the folder of the device that took it.
    /// `others` holds this device's own too: one restored after the trash let its file go comes
    /// back from there.
    pub(crate) fn still_media_plan(&self, link: &KlappeLink) -> MediaPlan {
        let mut plan = MediaPlan::new(&folder::<Sheet>(link), PICTURE_MAX_BYTES);
        let sheet: Sheet = self
            .project_file(self.project_root(link.project))
            .unwrap_or_default();
        for still in sheet.stills.iter().filter(|s| s.deleted().is_none()) {
            let device = still.born.device();
            let name = picture_name(still.id);
            if device == self.device() {
                plan.mine.push(name.clone());
            }
            plan.others.push(MediaRef { device, name });
        }

        plan
    }
}
