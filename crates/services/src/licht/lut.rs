//! The look LUTs of the monitor: loaded from a `.cube` file, kept as media files beside the
//! measurements' pictures, handed to the page as the chain its picture view runs.
//!
//! ```text
//! picked .cube in the outbox ──► light_add_lut ──► <id>.cube and its strip <id>.ppm (media),
//!                                                 the entry in licht.yaml
//! light_chain ──► { strip, size, matrix, encode }  the picture view's KanteLutLayer
//! ```

use companion_licht as licht;
use companion_licht::{Lut, LutEntry, LutInput};
use serde::Serialize;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Session;

const CUBE_EXT: &str = "cube";
/// The strip as binary PPM: Qt reads it without a plug-in, no encoder needed.
const STRIP_EXT: &str = "ppm";

/// A loaded LUT as the menu shows it.
#[derive(Debug, Serialize)]
pub struct LutView {
    pub id: Uuid,
    pub name: String,
    pub input: LutInput,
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
        let id = Uuid::new_v4();
        let strip_file = format!("{id}.{STRIP_EXT}");
        self.store().put_media(
            &strip_file,
            &ppm(lut.size * lut.size, lut.size, &lut.strip()),
        )?;
        self.store()
            .keep_media(outbox_file, &format!("{id}.{CUBE_EXT}"))?;

        let title = if lut.title.is_empty() {
            name.trim()
        } else {
            lut.title.as_str()
        };
        let entry = LutEntry {
            id,
            name: title.to_string(),
            input: LutInput::default(),
            size: lut.size,
        };
        self.edit_light(|book| {
            book.add_lut(entry);
            Ok(())
        })?;
        let _ = self.store().drop_outbox(outbox_file);

        Ok(id)
    }

    pub fn light_luts(&self) -> Vec<LutView> {
        let luts = &self.light.book.luts;

        luts.iter()
            .map(|l| LutView {
                id: l.id,
                name: l.name.clone(),
                input: l.input,
            })
            .collect()
    }

    pub fn set_light_lut_input(&mut self, id: Uuid, input: LutInput) -> Result<(), ServiceError> {
        self.edit_light(|book| book.set_lut_input(id, input))
    }

    /// Removes a LUT and its files for good.
    pub fn remove_light_lut(&mut self, id: Uuid) -> Result<(), ServiceError> {
        self.edit_light(|book| book.remove_lut(id))?;
        for ext in [CUBE_EXT, STRIP_EXT] {
            if let Err(e) = self.store().forget_media(&format!("{id}.{ext}")) {
                eprintln!("LUT file {id}.{ext} not removed: {e}");
            }
        }

        Ok(())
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
        let Some(entry) = self.light.book.luts.iter().find(|l| l.id == id) else {
            return Ok(None);
        };
        let Some(path) = self
            .store()
            .media_path(&format!("{}.{STRIP_EXT}", entry.id))?
        else {
            return Ok(None);
        };
        let encode = match entry.input {
            LutInput::LogC3 => "logc3",
            LutInput::AcesCct => "acescct",
            LutInput::Rec709 => "srgb",
        };

        Ok(Some(ChainView {
            strip: path.to_string_lossy().into_owned(),
            size: entry.size,
            matrix: licht::matrix_for(entry.input),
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
