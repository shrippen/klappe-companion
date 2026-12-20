//! What a backup holds (LF-61): every project with what the modules keep for it, as JSON. The
//! pictures, voice notes and LUT files are not in it, their entries are.
//!
//! ```text
//! { backup: 1, projects: [ head ],
//!   vfx:      { <project id>: the VFX document },
//!   sucher:   { <project id>: the Sucher's },
//!   material: { <project id>: the monitor's } }
//! ```
//! Each part carries its own schema. A backup of before the heads were apart has no `backup`, but
//! the schema of its VFX sheets (`schema: 8` and older), and none of the last three parts: what the
//! device has of these stays then.

use std::collections::BTreeMap;

use companion_licht::{Material, MaterialError};
use klappe_datenblatt::VfxError;
use klappe_sucher::{Sheet as Stills, SucherError};
use klappe_unterwegs::Entity;
use serde::{Deserialize, Serialize};
use serde_norway::Value;
use uuid::Uuid;

use crate::copy::ImportMode;
use crate::docs::{Doc, Stale};
use crate::error::ServiceError;
use crate::head::{take_heads, HeadMap, Project};
use crate::old::{deletion_marks, free_entries, keep_in_sight, split};
use crate::session::Session;
use crate::shared_file::SharedFile;
use crate::vfx::{SheetMap, VfxDoc};

type Files<T> = BTreeMap<Uuid, T>;

/// The version of this form. Raised when a part is added, moved or dropped; a part that changes
/// inside raises its own schema.
const BACKUP_SCHEMA: u32 = 1;
/// The last schema of the VFX sheets that a backup went by.
const LAST_SHEETS: u32 = 8;

#[derive(Serialize)]
struct Written<'a> {
    backup: u32,
    projects: Vec<&'a Project>,
    vfx: &'a SheetMap,
    sucher: Files<Stills>,
    material: Files<Material>,
}

/// As it lies in the file: each part is read by the one who knows it.
#[derive(Deserialize)]
struct Raw {
    backup: Option<u64>,
    schema: Option<u64>,
    projects: Vec<Value>,
    #[serde(default)]
    vfx: Files<Value>,
    #[serde(default)]
    sucher: Option<Files<Value>>,
    #[serde(default)]
    material: Option<Files<Value>>,
}

/// A backup, read.
pub(crate) struct Backup {
    heads: HeadMap,
    vfx: SheetMap,
    /// None in a backup that knows nothing of them.
    sucher: Option<Files<Stills>>,
    material: Option<Files<Material>>,
}

impl Backup {
    /// Reads all of it or refuses it: half a backup never becomes the data.
    pub(crate) fn read(text: &str) -> Result<Self, ServiceError> {
        Self::parts(text).map_err(|e| match e {
            e if of_another_app_version(&e) => e,
            _ => ServiceError::NotBackup,
        })
    }

    fn parts(text: &str) -> Result<Self, ServiceError> {
        let raw: Raw = serde_json::from_str(text)?;
        if form(raw.backup, raw.schema)? == Form::Sheets {
            return old_backup(raw.projects);
        }

        let mut heads = HeadMap::new();
        for head in raw.projects {
            let head = Project::read(head)?;
            heads.insert(head.id, head);
        }
        let mut vfx = SheetMap::new();
        for (id, doc) in raw.vfx {
            vfx.insert(id, VfxDoc::read(doc)?);
        }

        Ok(Self {
            heads,
            vfx,
            sucher: raw.sucher.map(files).transpose()?,
            material: raw.material.map(files).transpose()?,
        })
    }
}

/// The file is whole, but not of an app version this one reads.
fn of_another_app_version(error: &ServiceError) -> bool {
    matches!(
        error,
        ServiceError::NewerFile { .. }
            | ServiceError::Vfx(VfxError::SchemaTooNew { .. } | VfxError::SchemaTooOld { .. })
            | ServiceError::Sucher(SucherError::SchemaTooNew { .. })
            | ServiceError::Material(MaterialError::SchemaTooNew { .. })
    )
}

/// How a backup is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// Heads and the modules' parts.
    Parts,
    /// Each project one sheet with its head inside, up to `LAST_SHEETS`.
    Sheets,
}

/// The form by its two numbers; one this app does not know is refused.
fn form(backup: Option<u64>, sheets: Option<u64>) -> Result<Form, ServiceError> {
    match backup {
        Some(version) if version > u64::from(BACKUP_SCHEMA) => Err(ServiceError::NewerFile {
            doc: "backup",
            schema: u32::try_from(version).unwrap_or(u32::MAX),
        }),
        Some(_) => Ok(Form::Parts),
        None => {
            klappe_datenblatt::check_schema(sheets)?;
            // Only test builds before the first release wrote a later one.
            if let Some(found) = sheets.filter(|s| *s > u64::from(LAST_SHEETS)) {
                return Err(VfxError::SchemaTooNew {
                    found,
                    max: LAST_SHEETS,
                }
                .into());
            }

            Ok(Form::Sheets)
        }
    }
}

/// What is left of a backup without some projects.
pub(crate) enum Rest {
    /// It held none of them.
    Same,
    Less(String),
    Nothing,
}

/// The backup without the projects, of every form this app reads; all else stays as it is written
/// there, and a part it does not have is not added.
pub(crate) fn without(backup: &[u8], ids: &[Uuid]) -> Result<Rest, ServiceError> {
    let ids: Vec<String> = ids.iter().map(Uuid::to_string).collect();
    let mut raw: serde_json::Value = serde_json::from_slice(backup)?;
    let number = |key| raw.get(key).and_then(serde_json::Value::as_u64);
    form(number("backup"), number("schema"))?;
    let before = raw.clone();

    let projects = raw.get_mut("projects").and_then(|p| p.as_array_mut());
    let projects = projects.ok_or(ServiceError::Unknown {
        what: "part of a backup",
        name: "projects".to_string(),
    })?;
    projects.retain(|p| !ids.iter().any(|id| p["id"] == id.as_str()));
    let left = projects.len();
    for part in ["vfx", "sucher", "material"] {
        if let Some(files) = raw.get_mut(part).and_then(|f| f.as_object_mut()) {
            files.retain(|id, _| !ids.contains(id));
        }
    }

    Ok(match left {
        _ if raw == before => Rest::Same,
        0 => Rest::Nothing,
        _ => Rest::Less(serde_json::to_string_pretty(&raw)?),
    })
}

/// Reads the projects of `Form::Sheets`.
fn old_backup(projects: Vec<Value>) -> Result<Backup, ServiceError> {
    let projects: Result<Vec<_>, _> = projects.into_iter().map(split).collect();
    let mut projects = projects?;
    keep_in_sight(&mut projects);
    let marks = deletion_marks(projects.iter().map(|(head, _)| head));
    free_entries(&mut projects, &marks);

    let mut heads = HeadMap::new();
    let mut vfx = SheetMap::new();
    for (head, sheet) in projects {
        vfx.insert(head.id, VfxDoc::new(vec![sheet]));
        heads.insert(head.id, head);
    }

    Ok(Backup {
        heads,
        vfx,
        sucher: None,
        material: None,
    })
}

/// Through the module's own reader, which refuses a newer schema.
fn files<T: SharedFile>(raw: Files<Value>) -> Result<Files<T>, ServiceError> {
    raw.into_iter()
        .map(|(id, file)| Ok((id, T::read(&serde_norway::to_string(&file)?)?)))
        .collect()
}

/// Both: a document in both is joined.
fn merged(own: &SheetMap, other: SheetMap) -> SheetMap {
    let mut out = own.clone();
    for (id, doc) in other {
        let both = match out.get(&id) {
            Some(mine) => mine.merge(&doc),
            None => doc,
        };
        out.insert(id, both);
    }

    out
}

/// The backup's, and of the own those that `stay`.
fn with_kept<T: Clone>(mut backup: Files<T>, own: &Files<T>, stay: &[Uuid]) -> Files<T> {
    let kept = own.iter().filter(|(id, _)| stay.contains(id));
    backup.extend(kept.map(|(id, doc)| (*id, doc.clone())));

    backup
}

impl Session {
    /// All projects as the text of a backup file.
    pub(crate) fn backup_text(&self) -> Result<String, ServiceError> {
        let backup = Written {
            backup: BACKUP_SCHEMA,
            projects: self.heads().stored().values().collect(),
            vfx: self.sheet_docs(),
            sucher: self.project_files()?,
            material: self.project_files()?,
        };

        Ok(serde_json::to_string_pretty(&backup)?)
    }

    /// The backup becomes the data, or both are joined.
    pub(crate) fn take_backup(
        &mut self,
        backup: Backup,
        mode: ImportMode,
    ) -> Result<(), ServiceError> {
        // The modules' files go first: without its head a file shows nowhere and an import that
        // broke off is simply done again.
        match mode {
            ImportMode::Merge => {
                self.add_files(backup.sucher.unwrap_or_default())?;
                self.add_files(backup.material.unwrap_or_default())?;
                let heads = take_heads(self.heads().stored(), backup.heads);
                let vfx = merged(self.sheet_docs(), backup.vfx);

                self.replace_projects(heads, vfx, Stale::Keep)
            }
            ImportMode::Replace => {
                // Of a project deleted here, which the backup does not know, everything stays.
                let own = self.heads().stored().values();
                let stay: Vec<Uuid> = own
                    .filter(|p| p.is_deleted() && !backup.heads.contains_key(&p.id))
                    .map(|p| p.id)
                    .collect();
                let heads = with_kept(backup.heads, self.heads().stored(), &stay);
                let vfx = with_kept(backup.vfx, self.sheet_docs(), &stay);

                // All is written before anything goes: one that breaks off (a full phone) takes
                // no project away.
                let stills = backup
                    .sucher
                    .map(|f| self.put_files(f, &stay))
                    .transpose()?;
                let material = backup
                    .material
                    .map(|f| self.put_files(f, &stay))
                    .transpose()?;
                self.replace_projects(heads, vfx, Stale::Remove)?;
                if let Some(keep) = stills {
                    self.drop_files::<klappe_sucher::Sheet>(&keep)?;
                }
                if let Some(keep) = material {
                    self.drop_files::<companion_licht::Material>(&keep)?;
                }

                Ok(())
            }
        }
    }
}
