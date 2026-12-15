//! What was written before a project had a head of its own (schema 4 to 8 of the VFX data sheet):
//! name, deletion and joins of the project sat in the sheet. Reading it, and moving the documents
//! of such a data folder over, once.
//!
//! ```text
//! project-<id>.yaml ─► copy in auto/ ─► kopf-<id>.yaml ─► vfx-<id>.yaml ─► project-<id>.yaml gone
//! ```
//! Each step can be repeated: one that broke off is done again at the next start and joins with
//! what it finds. A document that cannot be read stays where it is and is named.

use companion_store::Store;
use klappe_datenblatt::{check_schema, Sheet, VfxError};
use klappe_unterwegs::{Belongs, Deleted, Mark, Reg, Stamp};
use serde::Deserialize;
use serde_norway::Value;
use uuid::Uuid;

use crate::docs::{Docs, Stale};
use crate::error::ServiceError;
use crate::head::{merge_heads, HeadMap, Project};
use crate::vfx::VfxDoc;

/// Documents of the projects: `project-<id>`.
const PREFIX: &str = "project-";
/// The first schema of a sheet that names no project.
pub(crate) const HEAD_APART: u64 = 9;

/// The project's part of such a sheet.
#[derive(Deserialize)]
struct OldHead {
    id: Uuid,
    born: Mark,
    project: Reg<String>,
    deleted: Deleted,
    #[serde(default)]
    belongs: Belongs,
}

/// A project of schema 4 to 8 as its head and its sheet, which keep its id.
pub(crate) fn split(project: Value) -> Result<(Project, Sheet), ServiceError> {
    let schema = project.get("schema").and_then(Value::as_u64);
    check_schema(schema)?;

    let head: OldHead = serde_norway::from_value(project.clone())?;
    let sheet: Sheet = serde_norway::from_value(project)?;

    Ok((
        Project::of_parts(head.id, head.born, head.project, head.deleted, head.belongs),
        sheet.read_up()?,
    ))
}

/// Moves the old documents over; the names of those that cannot be read.
pub(crate) fn migrate(store: &Store, at: Stamp) -> Result<Vec<String>, ServiceError> {
    let mut unreadable = Vec::new();
    for name in store.names(PREFIX)? {
        let split = store
            .load::<Value>(&name)
            .map_err(ServiceError::from)
            .and_then(|doc| split(doc.ok_or(VfxError::NoSchema)?));
        match split {
            Ok((head, sheet)) => move_over(store, at, &name, head, sheet)?,
            Err(e) => {
                eprintln!("{name} unreadable, skipped and kept: {e}");
                unreadable.push(name);
            }
        }
    }

    Ok(unreadable)
}

fn move_over(
    store: &Store,
    at: Stamp,
    name: &str,
    head: Project,
    sheet: Sheet,
) -> Result<(), ServiceError> {
    store.copy_to_auto(name, &format!("schema-8-{name}.yaml"))?;

    let id = head.id;
    let mut heads = Docs::<Project>::load(store)?;
    let next = merge_heads(heads.all(), HeadMap::from([(id, head)]));
    heads.save(store, at, next, Stale::Keep)?;

    let mut sheets = Docs::<VfxDoc>::load(store)?;
    let doc = VfxDoc::new(vec![sheet]);
    let both = sheets.of(id).map_or_else(|| doc.clone(), |d| d.merge(&doc));
    sheets.put(store, at, id, both)?;

    Ok(store.remove(name)?)
}
