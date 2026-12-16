//! The material of the open project (E-29): its LUTs, frames, false colour templates and targets of
//! the vectorscope, in `material-<project id>.yaml`; "Kein Projekt" has its own, under the nil id. The
//! data and its rules are in `companion-licht`.

use std::collections::BTreeMap;

use companion_licht::{
    merge, FalseColor, FrameSpec, Holds, LutSpec, Material, MaterialError, ScopeTarget, Spec,
};
use klappe_datenblatt::{Mark, Now};
use serde_norway::Value;
use uuid::Uuid;

use super::lut::{CUBE_EXT, STRIP_EXT};
use crate::error::ServiceError;
use crate::project_file::ProjectFile;
use crate::session::Session;

impl ProjectFile for Material {
    const PREFIX: &'static str = "material-";

    fn from_doc(doc: Value) -> Result<Self, ServiceError> {
        Ok(Material::try_from(doc)?)
    }

    fn high(&self) -> Mark {
        Material::high(self)
    }

    fn joined(self, other: Self) -> Self {
        merge(&[self, other])
    }
}

impl Session {
    /// The open project's material. One that cannot be read shows as empty; it is never written
    /// over (`edit_material`).
    pub(crate) fn material(&self) -> Material {
        self.project_file(self.current().unwrap_or_default())
            .unwrap_or_else(|e| {
                eprintln!("light material not read: {e}");
                Material::default()
            })
    }

    /// Runs `change` on the open project's material and saves it; nothing is kept when it fails.
    pub(super) fn edit_material<T>(
        &mut self,
        change: impl FnOnce(&mut Material, Now) -> Result<T, MaterialError>,
    ) -> Result<T, ServiceError> {
        self.edit_project_file(self.current().unwrap_or_default(), change)
    }

    /// The open project gets the material of `from` as entries of its own, the LUTs with their
    /// files; answers the new ids by the old ones. A LUT whose file is not here stays out; its
    /// strip is made when it is first shown, so it may be missing.
    pub(super) fn copy_material(&mut self, from: Uuid) -> BTreeMap<Uuid, Uuid> {
        let mut ids = BTreeMap::new();
        let Ok(source) = self.project_file::<Material>(from) else {
            return ids;
        };
        for lut in source.living::<LutSpec>() {
            let id = Uuid::new_v4();
            if self.copy_media(lut.id, id, CUBE_EXT) {
                self.copy_media(lut.id, id, STRIP_EXT);
                ids.insert(lut.id, id);
            }
        }

        let saved = self.edit_material(|m, now| {
            for lut in source.living::<LutSpec>() {
                if let Some(id) = ids.get(&lut.id) {
                    let size = lut.size.unwrap_or_default();
                    m.add_lut(*id, lut.spec.v.clone(), size, now)?;
                }
            }
            copy_living::<FrameSpec>(&source, m, &mut ids, now)?;
            copy_living::<FalseColor>(&source, m, &mut ids, now)?;
            copy_living::<ScopeTarget>(&source, m, &mut ids, now)
        });
        if let Err(e) = saved {
            eprintln!("light material not copied: {e}");
            ids.clear();
        }

        ids
    }

    fn copy_media(&self, from: Uuid, to: Uuid, ext: &str) -> bool {
        let bytes = self.store().read_media(&format!("{from}.{ext}"));

        match bytes {
            Ok(Some(bytes)) => self
                .store()
                .put_media(&format!("{to}.{ext}"), &bytes)
                .is_ok(),
            _ => false,
        }
    }
}

/// Adds each living entry of one kind to `to`, and notes its new id in `ids`.
fn copy_living<S: Spec>(
    from: &Material,
    to: &mut Material,
    ids: &mut BTreeMap<Uuid, Uuid>,
    now: Now,
) -> Result<(), MaterialError>
where
    Material: Holds<S>,
{
    for item in from.living::<S>() {
        ids.insert(item.id, to.add(item.spec.v.clone(), now)?);
    }

    Ok(())
}
