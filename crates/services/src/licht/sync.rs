//! Licht's share of the sync (E-29): the material of the linked project, joined from every device's
//! file in `unterwegs/material/`, and the files of its LUTs. The measurements stay on the phone.

use companion_licht::{device_yaml, merge, read_device, LutSpec, Material, DEVICE_FOLDER};
use klappe_datenblatt::Mark;
use klappe_remote::Fetched;
use uuid::Uuid;

use super::lut::CUBE_EXT;
use crate::error::ServiceError;
use crate::klappe::KlappeLink;
use crate::session::{shown_ids, Session};
use crate::sync_media::{MediaPlan, MediaRef};

/// A `.cube` with 65 steps per axis, the most there are, has about 11 MB, with every digit a
/// program can write 19 MB.
const LUT_MAX_BYTES: u64 = 32 * 1024 * 1024;

pub(crate) fn folder(link: &KlappeLink) -> String {
    format!("{}/{DEVICE_FOLDER}", link.folder)
}

/// What came of the device files.
pub(crate) struct Taken {
    /// Files left alone: Git conflict markers, a newer schema, unreadable.
    pub(crate) refused: Vec<String>,
    /// This device's file; none when there is nothing to share, or its own was left alone.
    pub(crate) own: Option<Vec<u8>>,
    /// There is something to share that this sync does not bring up.
    pub(crate) left_out: bool,
}

impl Session {
    /// Joins the device files into the linked project's material and makes this device's file;
    /// `own` is the name of that. Material that cannot be read or saved here is left as it is and
    /// not uploaded: the data of the other modules goes on.
    pub(crate) fn take_light(&mut self, project: Uuid, files: Vec<Fetched>, own: &str) -> Taken {
        let mut refused = Vec::new();
        let mut own_ok = true;
        let mut incoming = Vec::new();
        for file in files {
            match read(&file) {
                Ok(material) => incoming.push(material),
                Err(e) => {
                    eprintln!("light file {} left alone: {e}", file.path);
                    own_ok &= file.path != own;
                    refused.push(format!("material/{}", file.path));
                }
            }
        }

        let joined = self.join_light(project, incoming);
        if let Err(e) = &joined {
            eprintln!("light material not synced: {e}");
            refused.push(format!("material/{own}"));
        }
        let left_out = joined.is_err() || !own_ok;

        Taken {
            refused,
            own: joined.ok().flatten().filter(|_| own_ok),
            left_out,
        }
    }

    fn join_light(
        &mut self,
        project: Uuid,
        mut all: Vec<Material>,
    ) -> Result<Option<Vec<u8>>, ServiceError> {
        let id = self.light_root(project);
        let before = self.material_of(id)?;
        all.push(before.clone());
        let joined = merge(&all);
        if joined != before {
            self.save_material(id, &joined)?;
            self.note_mark(joined.high());
            self.drop_deleted_luts(&joined);
        }
        if joined == Material::default() {
            return Ok(None);
        }

        Ok(Some(device_yaml(&joined)?.into_bytes()))
    }

    /// The highest mark of the linked project's material.
    pub(crate) fn light_high(&self, project: Uuid) -> Mark {
        self.material_of(self.light_root(project))
            .map_or(Mark::ZERO, |m| m.high())
    }

    /// The highest mark of every project's material: the next mark lies above it too, else an edit
    /// after a restart would look older than the last sync.
    pub(crate) fn materials_high(&self) -> Mark {
        let projects = self.stored().iter().map(|sheet| sheet.id);

        projects
            .filter_map(|id| self.material_of(id).ok())
            .fold(Mark::ZERO, |high, material| high.max(material.high()))
    }

    /// The LUT files to move: each lies in the folder of the device that loaded it.
    pub(crate) fn light_media_plan(&self, link: &KlappeLink) -> MediaPlan {
        let mut plan = MediaPlan::new(&folder(link), LUT_MAX_BYTES);
        let material = self
            .material_of(self.light_root(link.project))
            .unwrap_or_default();
        for lut in material.living::<LutSpec>() {
            let name = format!("{}.{CUBE_EXT}", lut.id);
            let device = lut.born.device();
            if device == self.device() {
                plan.mine.push(name);
            } else {
                plan.others.push(MediaRef { device, name });
            }
        }

        plan
    }

    /// The project shown for `project`, whose document holds the material.
    fn light_root(&self, project: Uuid) -> Uuid {
        shown_ids(self.stored())(project)
    }
}

fn read(file: &Fetched) -> Result<Material, ServiceError> {
    let text = std::str::from_utf8(&file.bytes).map_err(|_| ServiceError::NotText)?;

    Ok(read_device(text)?)
}
