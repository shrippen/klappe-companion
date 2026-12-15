//! What a project's devices share for the monitor (Klappe's FORMAT.md, "Licht", E-29): look LUTs,
//! frames, false colour templates and targets of the vectorscope. Each device writes its own file
//! `unterwegs/material/<device>.yaml`; what holds is the union, per value the later mark.
//!
//! ```text
//! schema: 1
//! luts:          [ { id, born, size, spec: { v: {name, input}, at }, deleted } ]
//! frames:        [ { id, born,       spec: { v: {name, width, height}, at }, deleted } ]
//! false_colors:  [ …                 spec: { v: {name, bands: [{from, to, color}]}, at } … ]
//! scope_targets: [ …                 spec: { v: {name, cb, cr}, at } … ]
//! ```
//! Which of them is shown is each phone's own choice (`Look`) and not in here.

use std::collections::BTreeMap;

use klappe_unterwegs::{Deleted, DeviceId, Mark, Now, Reg};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_norway::Value;
use uuid::Uuid;

use crate::chain::LutInput;
use crate::look::RATIO_RANGE;
use crate::templates::Band;

/// The schema this crate writes and the newest it reads.
const SCHEMA: u32 = 1;
/// The folder of the device files inside a Klappe project.
pub const DEVICE_FOLDER: &str = "unterwegs/material";
/// Git writes this at the start of a line where a merge left a conflict.
const CONFLICT_MARK: &str = "<<<<<<<";
/// The steps per axis a LUT may have.
const LUT_SIZES: core::ops::RangeInclusive<usize> = 2..=65;
/// How far a target lies from the middle of the vectorscope, at most.
const CHROMA_RANGE: core::ops::RangeInclusive<f64> = -0.5..=0.5;

/// What can go wrong when reading, writing or changing the material.
#[derive(Debug, thiserror::Error)]
pub enum MaterialError {
    #[error("no entry {0}")]
    NotFound(Uuid),
    #[error("device file has no schema number")]
    NoSchema,
    #[error("schema {found} is newer than this app reads ({SCHEMA})")]
    SchemaTooNew { found: u64 },
    #[error("Git conflict markers at line {line}")]
    Conflict { line: usize },
    #[error("a value lies outside what can be shown")]
    OutOfBounds,
    #[error("yaml: {0}")]
    Yaml(#[from] serde_norway::Error),
}

/// What an entry says, apart from its id and marks.
pub trait Spec: Clone + Serialize + DeserializeOwned {
    /// Inside the bounds of FORMAT.md.
    fn is_valid(&self) -> bool;
}

/// A look LUT; its file is `<id>.cube`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LutSpec {
    pub name: String,
    pub input: LutInput,
}

/// A frame as the person typed it: 2.39 by 1, or 1920 by 1080.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameSpec {
    /// May be empty.
    pub name: String,
    pub width: f64,
    pub height: f64,
}

/// A false colour template of the project's own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FalseColor {
    pub name: String,
    /// The darkest first.
    pub bands: Vec<Band>,
}

/// A colour to hit in the vectorscope (Rec. 709 colour differences).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScopeTarget {
    pub name: String,
    pub cb: f64,
    pub cr: f64,
}

impl Spec for LutSpec {
    fn is_valid(&self) -> bool {
        true
    }
}

impl Spec for FrameSpec {
    fn is_valid(&self) -> bool {
        self.width > 0.0 && self.height > 0.0 && RATIO_RANGE.contains(&(self.width / self.height))
    }
}

impl Spec for FalseColor {
    fn is_valid(&self) -> bool {
        let mut bands = self.bands.clone();
        bands.sort_by(|a, b| a.from.total_cmp(&b.from));
        let each = bands
            .iter()
            .all(|b| b.from >= 0.0 && b.to <= 1.0 && b.from < b.to);

        each && bands.windows(2).all(|pair| pair[0].to <= pair[1].from)
    }
}

impl Spec for ScopeTarget {
    fn is_valid(&self) -> bool {
        CHROMA_RANGE.contains(&self.cb) && CHROMA_RANGE.contains(&self.cr)
    }
}

/// An entry. `spec` changes as a whole, so two edits of one entry never mix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item<S> {
    pub id: Uuid,
    pub born: Mark,
    /// A LUT's steps per axis, which never change; none for the others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<usize>,
    pub spec: Reg<S>,
    pub deleted: Deleted,
}

impl<S> Item<S> {
    pub fn is_living(&self) -> bool {
        self.deleted.v.is_none()
    }
}

/// One device's file, or the union of several. Reading it skips an entry that cannot be shown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Value")]
pub struct Material {
    schema: u32,
    pub luts: Vec<Item<LutSpec>>,
    pub frames: Vec<Item<FrameSpec>>,
    pub false_colors: Vec<Item<FalseColor>>,
    pub scope_targets: Vec<Item<ScopeTarget>>,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            luts: Vec::new(),
            frames: Vec::new(),
            false_colors: Vec::new(),
            scope_targets: Vec::new(),
        }
    }
}

/// The list of one kind of entry.
pub trait Holds<S: Spec> {
    fn list(&self) -> &Vec<Item<S>>;
    fn list_mut(&mut self) -> &mut Vec<Item<S>>;
}

macro_rules! holds {
    ($spec:ty, $field:ident) => {
        impl Holds<$spec> for Material {
            fn list(&self) -> &Vec<Item<$spec>> {
                &self.$field
            }
            fn list_mut(&mut self) -> &mut Vec<Item<$spec>> {
                &mut self.$field
            }
        }
    };
}

holds!(LutSpec, luts);
holds!(FrameSpec, frames);
holds!(FalseColor, false_colors);
holds!(ScopeTarget, scope_targets);

impl Material {
    /// Adds a LUT whose file is kept under `id`.
    pub fn add_lut(
        &mut self,
        id: Uuid,
        spec: LutSpec,
        size: usize,
        now: Now,
    ) -> Result<(), MaterialError> {
        if !LUT_SIZES.contains(&size) {
            return Err(MaterialError::OutOfBounds);
        }
        self.luts.push(item(id, Some(size), spec, now));

        Ok(())
    }

    /// Adds an entry of any other kind; nothing is added out of bounds.
    pub fn add<S: Spec>(&mut self, spec: S, now: Now) -> Result<Uuid, MaterialError>
    where
        Self: Holds<S>,
    {
        if !spec.is_valid() {
            return Err(MaterialError::OutOfBounds);
        }
        let id = Uuid::new_v4();
        self.list_mut().push(item(id, None, spec, now));

        Ok(id)
    }

    /// Says an entry anew, as a whole.
    pub fn change<S: Spec>(&mut self, id: Uuid, spec: S, now: Now) -> Result<(), MaterialError>
    where
        Self: Holds<S>,
    {
        if !spec.is_valid() {
            return Err(MaterialError::OutOfBounds);
        }
        find(self.list_mut(), id)?.spec = Reg::new(spec, now.mark);

        Ok(())
    }

    /// Hides an entry on every device; nothing is removed.
    pub fn delete<S: Spec>(&mut self, id: Uuid, now: Now) -> Result<(), MaterialError>
    where
        Self: Holds<S>,
    {
        find(self.list_mut(), id)?.deleted = Reg::new(Some(now.mark), now.mark);

        Ok(())
    }

    /// The living entries, the oldest first.
    pub fn living<S: Spec>(&self) -> Vec<&Item<S>>
    where
        Self: Holds<S>,
    {
        let mut found: Vec<_> = self.list().iter().filter(|i| i.is_living()).collect();
        found.sort_by_key(|i| (i.born, i.id));

        found
    }

    /// The highest mark in here.
    pub fn high(&self) -> Mark {
        [
            highest(&self.luts),
            highest(&self.frames),
            highest(&self.false_colors),
            highest(&self.scope_targets),
        ]
        .into_iter()
        .max()
        .unwrap_or(Mark::ZERO)
    }
}

fn item<S>(id: Uuid, size: Option<usize>, spec: S, now: Now) -> Item<S> {
    Item {
        id,
        born: now.mark,
        size,
        spec: Reg::new(spec, now.mark),
        deleted: Reg::zero(None),
    }
}

fn find<S>(items: &mut [Item<S>], id: Uuid) -> Result<&mut Item<S>, MaterialError> {
    items
        .iter_mut()
        .find(|i| i.id == id)
        .ok_or(MaterialError::NotFound(id))
}

fn highest<S>(items: &[Item<S>]) -> Mark {
    items
        .iter()
        .flat_map(|i| [i.born, i.spec.at, i.deleted.at])
        .max()
        .unwrap_or(Mark::ZERO)
}

/// The union of device files: per id one entry, per register the later mark. Independent of order
/// and repetition.
pub fn merge(files: &[Material]) -> Material {
    Material {
        schema: SCHEMA,
        luts: union(files.iter().map(|f| &f.luts)),
        frames: union(files.iter().map(|f| &f.frames)),
        false_colors: union(files.iter().map(|f| &f.false_colors)),
        scope_targets: union(files.iter().map(|f| &f.scope_targets)),
    }
}

fn union<'a, S: Spec + 'a>(lists: impl Iterator<Item = &'a Vec<Item<S>>>) -> Vec<Item<S>> {
    let mut found: BTreeMap<Uuid, Item<S>> = BTreeMap::new();
    for item in lists.flatten() {
        let joined = match found.get(&item.id) {
            Some(old) => Item {
                id: old.id,
                // Never change; if they differ anyway (a bug), every device takes the same.
                born: old.born.min(item.born),
                size: old.size.min(item.size),
                spec: old.spec.join(&item.spec),
                deleted: old.deleted.join(&item.deleted),
            },
            None => item.clone(),
        };
        found.insert(item.id, joined);
    }

    found.into_values().collect()
}

/// The name of a device's file in `DEVICE_FOLDER`.
pub fn device_file(device: DeviceId) -> String {
    format!("{device}.yaml")
}

/// The whole file.
pub fn device_yaml(material: &Material) -> Result<String, MaterialError> {
    Ok(serde_norway::to_string(material)?)
}

/// Reads a device file. One with Git conflict markers or a newer schema is refused; the caller
/// must then leave it as it is. An entry out of bounds or with a name this app does not know is
/// skipped, the others hold.
pub fn read_device(yaml: &str) -> Result<Material, MaterialError> {
    if let Some(index) = yaml.lines().position(|l| l.starts_with(CONFLICT_MARK)) {
        return Err(MaterialError::Conflict { line: index + 1 });
    }

    serde_norway::from_str::<Value>(yaml)?.try_into()
}

impl TryFrom<Value> for Material {
    type Error = MaterialError;

    fn try_from(value: Value) -> Result<Self, MaterialError> {
        let found = value
            .get("schema")
            .and_then(Value::as_u64)
            .ok_or(MaterialError::NoSchema)?;
        if found > u64::from(SCHEMA) {
            return Err(MaterialError::SchemaTooNew { found });
        }

        let mut luts: Vec<Item<LutSpec>> = readable(&value, "luts");
        luts.retain(|l| l.size.is_some_and(|s| LUT_SIZES.contains(&s)));

        Ok(Self {
            schema: SCHEMA,
            luts,
            frames: readable(&value, "frames"),
            false_colors: readable(&value, "false_colors"),
            scope_targets: readable(&value, "scope_targets"),
        })
    }
}

/// The entries of a list that can be read and shown.
fn readable<S: Spec>(file: &Value, key: &str) -> Vec<Item<S>> {
    let Some(entries) = file.get(key).and_then(Value::as_sequence) else {
        return Vec::new();
    };

    entries
        .iter()
        .filter_map(|e| serde_norway::from_value::<Item<S>>(e.clone()).ok())
        .filter(|i| i.spec.v.is_valid())
        .collect()
}

#[cfg(test)]
mod tests;
