//! Licht's share of the sync (E-29): the material of the linked project, joined from every device's
//! file in `unterwegs/material/`, and the files of its LUTs. The measurements stay on the phone.

use companion_licht::{device_yaml, read_device, LutSpec, Material, DEVICE_FOLDER};
use klappe_remote::Fetched;
use uuid::Uuid;

use super::lut::CUBE_EXT;
use crate::error::ServiceError;
use crate::klappe::KlappeLink;
use crate::session::Session;
use crate::shared_file::{folder, SharedFile, Taken};
use crate::sync_media::{MediaPlan, MediaRef};

/// A `.cube` with 65 steps per axis, the most there are, has about 11 MB, with every digit a
/// program can write 19 MB.
const LUT_MAX_BYTES: u64 = 32 * 1024 * 1024;

impl SharedFile for Material {
    const FOLDER: &'static str = DEVICE_FOLDER;

    fn read(text: &str) -> Result<Self, ServiceError> {
        Ok(read_device(text)?)
    }

    fn write(&self) -> Result<String, ServiceError> {
        Ok(device_yaml(self)?)
    }
}

impl Session {
    /// Takes the other devices' material; the files of LUTs they took out go here too.
    pub(crate) fn take_material(&mut self, project: Uuid, files: Vec<Fetched>, own: &str) -> Taken {
        let taken = self.take_files::<Material>(project, files, own);
        if let Ok(material) = self.project_file(self.project_root(project)) {
            self.drop_deleted_luts(&material);
        }

        taken
    }

    /// The LUT files to move: each lies in the folder of the device that loaded it.
    /// `others` holds this device's own too: a project that left the phone and is taken anew from
    /// its folder gets them back from there.
    pub(crate) fn lut_media_plan(&self, link: &KlappeLink) -> MediaPlan {
        let mut plan = MediaPlan::new(&folder::<Material>(link), LUT_MAX_BYTES);
        let material: Material = self
            .project_file(self.project_root(link.project))
            .unwrap_or_default();
        for lut in material.living::<LutSpec>() {
            let name = format!("{}.{CUBE_EXT}", lut.id);
            let device = lut.born.device();
            if device == self.device() {
                plan.mine.push(name.clone());
            }
            plan.others.push(MediaRef { device, name });
        }

        plan
    }
}
