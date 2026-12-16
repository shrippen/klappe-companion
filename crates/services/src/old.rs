//! What was written before a project had a head of its own (schema 4 to 8 of the VFX data sheet):
//! name, deletion and joins of the project sat in the sheet. Reading it, and moving the documents
//! of such a data folder over, once.
//!
//! ```text
//! project-<id>.yaml ─► copy in auto/ ─► vfx-<id>.yaml ─► kopf-<id>.yaml ─► project-<id>.yaml gone
//! ```
//! Each step can be repeated: one that broke off is done again at the next start and joins with
//! what it finds; the head goes last, so a project is never shown without its data. A document
//! that cannot be read or moved (a full phone) stays where it is and is named.

use std::collections::BTreeSet;

use companion_store::Store;
use klappe_datenblatt::{check_schema, read_as_one, Sheet, VfxError};
use klappe_unterwegs::{roots, Belongs, Deleted, Entity, Mark, Reg, Stamp};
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

/// Takes back the deletion of projects that were in sight all the same: until schema 8 a deleted
/// project was shown while it, or one joined into it, held a day the deletion did not know. Now
/// the head alone decides. True for each project it did that to.
pub(crate) fn keep_in_sight(projects: &mut [(Project, Sheet)]) -> Vec<bool> {
    let heads: Vec<Project> = projects.iter().map(|(head, _)| head.clone()).collect();
    let roots = roots(&heads);
    let root = |head: &Project| roots.get(&head.id).copied().unwrap_or(head.id);
    let in_sight = |id: Uuid| {
        let group = projects.iter().filter(|(head, _)| root(head) == id);
        let sheets: Vec<Sheet> = group.map(|(_, sheet)| sheet.clone()).collect();

        read_as_one(&sheets).is_some_and(|sheet| !sheet.live_days().is_empty())
    };
    let kept: Vec<bool> = heads
        .iter()
        .map(|head| head.is_deleted() && in_sight(head.id))
        .collect();
    for ((head, _), _) in projects.iter_mut().zip(&kept).filter(|(_, kept)| **kept) {
        // At the deletion's own mark "not deleted" wins a join.
        head.deleted.v = None;
    }

    kept
}

/// Takes back the deletion of what went with its project: until schema 8 deleting a project marked
/// its days, takes and splats too, all with the project's own mark. Now the head alone says it;
/// those marks would empty the project of a device that still has it. `marks` are those of the
/// projects' deletions (`deletion_marks`).
pub(crate) fn free_entries(projects: &mut [(Project, Sheet)], marks: &BTreeSet<Mark>) {
    for (_, sheet) in projects {
        let days = sheet.days.iter_mut().map(|d| &mut d.deleted);
        let takes = sheet.takes.iter_mut().map(|t| &mut t.deleted);
        let splats = sheet.splats.iter_mut().map(|s| &mut s.deleted);
        for deleted in days.chain(takes).chain(splats) {
            if deleted.v.is_some_and(|mark| marks.contains(&mark)) {
                // At the deletion's own mark "not deleted" wins a join.
                deleted.v = None;
            }
        }
    }
}

/// The marks of the last deletion or restore of each project; a mark is one edit's alone.
pub(crate) fn deletion_marks<'a>(heads: impl IntoIterator<Item = &'a Project>) -> BTreeSet<Mark> {
    heads.into_iter().map(|head| head.deleted.at).collect()
}

/// The names of the old documents that stay where they are.
#[derive(Debug, Default)]
pub(crate) struct Left {
    pub(crate) unreadable: Vec<String>,
    /// Sound, but not moved yet (a full phone).
    pub(crate) unmoved: Vec<String>,
}

/// Moves the old documents over.
pub(crate) fn migrate(store: &Store, at: Stamp) -> Result<Left, ServiceError> {
    let mut left = Left::default();
    let mut names = Vec::new();
    let mut projects = Vec::new();
    for name in store.names(PREFIX)? {
        let split = store
            .load::<Value>(&name)
            .map_err(ServiceError::from)
            .and_then(|doc| split(doc.ok_or(VfxError::NoSchema)?));
        match split {
            Ok(project) => {
                names.push(name);
                projects.push(project);
            }
            Err(e) => {
                eprintln!("{name} unreadable, skipped and kept: {e}");
                left.unreadable.push(name);
            }
        }
    }

    // Those kept in sight go first: if this breaks off, the next start still finds the days that
    // keep them there.
    let kept = keep_in_sight(&mut projects);
    // One that broke off has moved some already: their heads still hold the mark.
    let moved = Docs::<Project>::load(store)?;
    let heads = projects.iter().map(|(head, _)| head);
    let marks = deletion_marks(heads.chain(moved.all().values()));
    free_entries(&mut projects, &marks);
    let mut moves: Vec<_> = kept
        .into_iter()
        .zip(names.into_iter().zip(projects))
        .collect();
    moves.sort_by_key(|(kept, _)| !kept);
    let mut moves = moves.into_iter().map(|(_, m)| m);
    while let Some((name, (head, sheet))) = moves.next() {
        if let Err(e) = move_over(store, at, &name, head, sheet) {
            eprintln!("{name} not moved, the next start tries again: {e}");
            left.unmoved.push(name);
            left.unmoved.extend(moves.map(|(name, _)| name));
            break;
        }
    }

    Ok(left)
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
    let mut sheets = Docs::<VfxDoc>::load(store)?;
    let doc = VfxDoc::new(vec![sheet]);
    let both = sheets.of(id).map_or_else(|| doc.clone(), |d| d.merge(&doc));
    sheets.put(store, at, id, both)?;

    let mut heads = Docs::<Project>::load(store)?;
    let next = merge_heads(heads.all(), HeadMap::from([(id, head)]));
    heads.save(store, at, next, Stale::Keep)?;

    Ok(store.remove(name)?)
}
