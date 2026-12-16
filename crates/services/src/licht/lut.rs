//! The look LUTs of the monitor: loaded from a `.cube` file, kept as media files beside the
//! measurements' pictures, handed to the page as the chain its picture view runs.
//!
//! ```text
//! picked .cube in the outbox ──► light_add_lut ──► <id>.cube and its strip <id>.ppm (media),
//!                                                 the entry in the project's material
//! light_chain ──► { strip, size, matrix, encode }  the picture view's KanteLutLayer
//! ```

use std::path::PathBuf;

use companion_licht as licht;
use companion_licht::{Item, Lut, LutInput, LutSpec, Material, MaterialError};
use serde::Serialize;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Session;

pub(super) const CUBE_EXT: &str = "cube";
/// The strip as binary PPM: Qt reads it without a plug-in, no encoder needed.
pub(super) const STRIP_EXT: &str = "ppm";

/// A loaded LUT as the menu shows it.
#[derive(Debug, Serialize)]
pub struct LutView {
    pub id: Uuid,
    pub name: String,
    pub input: LutInput,
    /// Its file is on this device; before, it comes with a sync.
    pub here: bool,
}

/// What the picture view runs: decode sRGB, the matrix, encode for the LUT, the LUT's strip.
#[derive(Debug, Serialize)]
pub struct ChainView {
    pub strip: String,
    pub size: usize,
    pub matrix: licht::Matrix,
    /// The LUT's input curve as Kante names it: "logc3", "acescct", "srgb".
    pub encode: &'static str,
}

impl Session {
    /// Loads a `.cube` file the page copied into the outbox; the page shows it.
    /// `name` is the file's name, taken when the file has no title.
    pub fn light_add_lut(&mut self, outbox_file: &str, name: &str) -> Result<Uuid, ServiceError> {
        let bytes = self.store().read_outbox(outbox_file)?;
        let lut = Lut::parse(&String::from_utf8_lossy(&bytes))?;
        let title = if lut.title.is_empty() {
            name.trim()
        } else {
            lut.title.as_str()
        };
        let spec = LutSpec {
            name: title.to_string(),
            input: LutInput::default(),
        };

        self.keeping(outbox_file, |s, keeping| {
            let id = Uuid::new_v4();
            keeping.made(&format!("{id}.{STRIP_EXT}"), &strip_file(&lut))?;
            keeping.file(&format!("{id}.{CUBE_EXT}"))?;

            s.edit_material(|m, now| m.add_lut(id, spec, lut.size, now))
                .map(|()| id)
        })
    }

    /// The project's LUTs, the oldest first.
    pub fn light_luts(&self) -> Vec<LutView> {
        let material = self.material();

        material
            .living::<LutSpec>()
            .into_iter()
            .map(|l| LutView {
                id: l.id,
                name: l.spec.v.name.clone(),
                input: l.spec.v.input,
                here: self.has_cube(l.id),
            })
            .collect()
    }

    pub fn set_light_lut_input(&mut self, id: Uuid, input: LutInput) -> Result<(), ServiceError> {
        let entry = self.lut_entry(id).ok_or(MaterialError::NotFound(id))?;
        let spec = LutSpec {
            input,
            ..entry.spec.v
        };

        self.edit_material(|m, now| m.change(id, spec, now))
    }

    /// Takes a LUT out of the project, on every device; its files here go.
    pub fn remove_light_lut(&mut self, id: Uuid) -> Result<(), ServiceError> {
        self.edit_material(|m, now| m.delete::<LutSpec>(id, now))?;
        self.drop_lut_files(id);

        Ok(())
    }

    /// Removes the files of the LUTs another device took out of the project.
    pub(super) fn drop_deleted_luts(&self, material: &Material) {
        for lut in material.luts.iter().filter(|l| !l.is_living()) {
            self.drop_lut_files(lut.id);
        }
    }

    /// The LUT files of the project.
    pub(crate) fn lut_files(&self, project: Uuid) -> Result<Vec<String>, ServiceError> {
        let material: Material = self.project_file(project)?;
        let names =
            |lut: &Item<LutSpec>| [CUBE_EXT, STRIP_EXT].map(|ext| format!("{}.{ext}", lut.id));

        Ok(material.luts.iter().flat_map(names).collect())
    }

    fn drop_lut_files(&self, id: Uuid) {
        for ext in [CUBE_EXT, STRIP_EXT] {
            if let Err(e) = self.store().forget_media(&format!("{id}.{ext}")) {
                eprintln!("LUT file {id}.{ext} not removed: {e}");
            }
        }
    }

    fn has_cube(&self, id: Uuid) -> bool {
        let path = self.store().media_path(&format!("{id}.{CUBE_EXT}"));

        matches!(path, Ok(Some(_)))
    }

    /// The strip of a LUT; made here when only its `.cube` came with a sync. None while that is
    /// not here yet.
    fn lut_strip(&self, id: Uuid) -> Result<Option<PathBuf>, ServiceError> {
        let file = format!("{id}.{STRIP_EXT}");
        if let Some(path) = self.store().media_path(&file)? {
            return Ok(Some(path));
        }
        let Some(cube) = self.store().read_media(&format!("{id}.{CUBE_EXT}"))? else {
            return Ok(None);
        };
        self.keep_strip(id, &Lut::parse(&String::from_utf8_lossy(&cube))?)?;

        Ok(self.store().media_path(&file)?)
    }

    fn keep_strip(&self, id: Uuid, lut: &Lut) -> Result<(), ServiceError> {
        Ok(self
            .store()
            .put_media(&format!("{id}.{STRIP_EXT}"), &strip_file(lut))?)
    }

    /// The LUT, while it is in the project.
    pub(crate) fn lut_entry(&self, id: Uuid) -> Option<Item<LutSpec>> {
        let material = self.material();

        material
            .living::<LutSpec>()
            .into_iter()
            .find(|l| l.id == id)
            .cloned()
    }

    /// The chain of the picture view; none while no LUT is shown.
    pub fn light_chain(&self) -> Result<Option<ChainView>, ServiceError> {
        let look = self.light_look();

        match look.lut.filter(|_| look.lut_on) {
            Some(id) => self.light_chain_of(id),
            None => Ok(None),
        }
    }

    /// The chain of a loaded LUT, for a page with its own choice; none once it is removed.
    pub fn light_chain_of(&self, id: Uuid) -> Result<Option<ChainView>, ServiceError> {
        let Some(entry) = self.lut_entry(id) else {
            return Ok(None);
        };
        let Some(path) = self.lut_strip(id)? else {
            return Ok(None);
        };
        let encode = match entry.spec.v.input {
            LutInput::LogC3 => "logc3",
            LutInput::AcesCct => "acescct",
            LutInput::Rec709 => "srgb",
        };

        Ok(Some(ChainView {
            strip: path.to_string_lossy().into_owned(),
            size: entry.size.unwrap_or_default(),
            matrix: licht::matrix_for(entry.spec.v.input),
            encode,
        }))
    }
}

/// RGBA bytes as a binary PPM (P6), alpha dropped.
fn ppm(width: usize, height: usize, rgba: &[u8]) -> Vec<u8> {
    let mut out = format!("P6\n{width} {height}\n255\n").into_bytes();
    out.extend(
        rgba.as_chunks::<4>()
            .0
            .iter()
            .flat_map(|px| [px[0], px[1], px[2]]),
    );

    out
}

/// The LUT laid out as a picture, which the shader reads.
fn strip_file(lut: &Lut) -> Vec<u8> {
    ppm(lut.size * lut.size, lut.size, &lut.strip())
}
