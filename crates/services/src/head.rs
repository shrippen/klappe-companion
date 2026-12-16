//! The projects of the device (E-27): what each is called, whether it is deleted and which
//! older one it was joined into. The shell's, whatever modules keep data for them.
//!
//! ```text
//! <data>/kopf-<id>.yaml   one head per project, with marks; deleted ones too (hidden, LF-63)
//! <data>/vfx-<id>.yaml, sucher-<id>.yaml, material-<id>.yaml   the modules' data of it
//! ```
//! Joining (LF-05) copies no head: the younger gets an edge to the older, and both read as one,
//! under the id of the oldest (`roots`). Nothing here leaves the device but in a backup.

use std::collections::BTreeMap;

use companion_store::Store;
use klappe_unterwegs::{
    age, clean_name, roots, Belongs, Deleted, Entity, Mark, Now, Part, Reg, SetError, Stamp,
};
use serde::{Deserialize, Serialize};
use serde_norway::Value;
use uuid::Uuid;

use crate::docs::{Doc, Docs, Stale};
use crate::error::ServiceError;

/// The schema of a head's document.
const HEAD_SCHEMA: u32 = 1;

/// What the trash calls a deleted project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Project,
}

impl Kind {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Kind::Project => "ui.trash.kind.project",
        }
    }
}

/// One project's head.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Project {
    schema: u32,
    pub(crate) id: Uuid,
    pub(crate) born: Mark,
    pub(crate) name: Reg<String>,
    pub(crate) deleted: Deleted,
    #[serde(default)]
    pub(crate) belongs: Belongs,
}

impl Project {
    pub(crate) fn new(name: &str, now: Now) -> Result<Self, SetError> {
        Ok(Self::of_parts(
            Uuid::new_v4(),
            now.mark,
            Reg::new(clean_name(name)?, now.mark),
            Reg::zero(None),
            Belongs::default(),
        ))
    }

    /// A head from what an older schema kept elsewhere.
    pub(crate) fn of_parts(
        id: Uuid,
        born: Mark,
        name: Reg<String>,
        deleted: Deleted,
        belongs: Belongs,
    ) -> Self {
        Self {
            schema: HEAD_SCHEMA,
            id,
            born,
            name,
            deleted,
            belongs,
        }
    }

    /// Two copies of one head: per value the later change wins.
    pub(crate) fn merge(&self, other: &Self) -> Self {
        Self {
            schema: HEAD_SCHEMA,
            id: self.id,
            born: self.born.min(other.born),
            name: self.name.join(&other.name),
            deleted: self.deleted.join(&other.deleted),
            belongs: self.belongs.join(&other.belongs),
        }
    }

    pub(crate) fn high(&self) -> Mark {
        [self.born, self.name.at, self.deleted.at]
            .into_iter()
            .chain(self.belongs.marks())
            .max()
            .unwrap_or(Mark::ZERO)
    }
}

impl Entity for Project {
    fn id(&self) -> Uuid {
        self.id
    }

    fn born(&self) -> Mark {
        self.born
    }

    fn deleted(&self) -> Option<Mark> {
        self.deleted.v
    }
}

impl Part for Project {
    fn links(&self) -> Vec<Uuid> {
        self.belongs.links()
    }
}

impl Doc for Project {
    const PREFIX: &'static str = "kopf-";

    fn read(doc: Value) -> Result<Self, ServiceError> {
        let schema = doc.get("schema").and_then(Value::as_u64).unwrap_or(0);
        if schema > u64::from(HEAD_SCHEMA) {
            return Err(ServiceError::NewerFile {
                doc: "kopf",
                schema: u32::try_from(schema).unwrap_or(u32::MAX),
            });
        }

        Ok(serde_norway::from_value(doc)?)
    }
}

pub(crate) type HeadMap = BTreeMap<Uuid, Project>;

/// Both lists: a project in both is merged.
pub(crate) fn merge_heads(own: &HeadMap, other: HeadMap) -> HeadMap {
    let mut out = own.clone();
    for (id, head) in other {
        let merged = match out.get(&id) {
            Some(mine) => mine.merge(&head),
            None => head,
        };
        out.insert(id, merged);
    }

    out
}

/// The device's heads with those of a backup. A deletion is only the device's own that made it
/// (LF-61): what is in sight on one of the two sides is in sight afterwards, also when the other
/// joins it into a deleted one.
pub(crate) fn take_heads(own: &HeadMap, backup: HeadMap) -> HeadMap {
    let seen = [in_sight(own), in_sight(&backup)].concat();
    let mut out = merge_heads(own, backup);

    let roots = roots_of(&out);
    for id in seen {
        let root = roots.get(&id).copied().unwrap_or(id);
        if let Some(head) = out.get_mut(&root) {
            head.deleted.v = None;
        }
    }

    out
}

/// The projects shown under an id that is not deleted.
fn in_sight(heads: &HeadMap) -> Vec<Uuid> {
    let roots = roots_of(heads).into_iter();
    let shown = roots.filter(|(_, root)| heads.get(root).is_some_and(|head| !head.is_deleted()));

    shown.map(|(id, _)| id).collect()
}

/// The id each project is shown under.
fn roots_of(heads: &HeadMap) -> BTreeMap<Uuid, Uuid> {
    roots(&heads.values().cloned().collect::<Vec<_>>())
}

/// The heads of the device, as stored and as shown.
#[derive(Debug)]
pub(crate) struct Heads {
    docs: Docs<Project>,
    /// The projects as shown, deleted ones too, the oldest first.
    view: Vec<Project>,
    roots: BTreeMap<Uuid, Uuid>,
}

impl Heads {
    pub(crate) fn load(store: &Store) -> Result<Self, ServiceError> {
        let docs = Docs::load(store)?;
        let mut heads = Self {
            docs,
            view: Vec::new(),
            roots: BTreeMap::new(),
        };
        heads.read_as_one();

        Ok(heads)
    }

    pub(crate) fn stored(&self) -> &HeadMap {
        self.docs.all()
    }

    pub(crate) fn view(&self) -> &[Project] {
        &self.view
    }

    /// The project `id` as shown.
    pub(crate) fn of(&self, id: Uuid) -> Option<&Project> {
        self.view.iter().find(|p| p.id == id)
    }

    /// The id the project is shown under: its own, or that of the oldest it was joined with.
    pub(crate) fn root(&self, id: Uuid) -> Uuid {
        self.roots.get(&id).copied().unwrap_or(id)
    }

    pub(crate) fn unreadable(&self) -> &[String] {
        self.docs.unreadable()
    }

    pub(crate) fn high(&self) -> Mark {
        let marks = self.docs.all().values().map(Project::high);

        marks.max().unwrap_or(Mark::ZERO)
    }

    pub(crate) fn living(&self) -> impl Iterator<Item = &Project> {
        self.view.iter().filter(|p| !p.is_deleted())
    }

    /// `next` with the projects `a` and `b` joined: the younger belongs to the older.
    pub(crate) fn joined(&self, a: Uuid, b: Uuid, now: Now) -> Result<HeadMap, ServiceError> {
        let (a, b) = (self.root(a), self.root(b));
        let find = |id| self.stored().get(&id).ok_or(ServiceError::NoProject);
        let (x, y) = (find(a)?, find(b)?);
        if a == b {
            return Err(ServiceError::OneProject);
        }

        let (older, younger) = if age(x) < age(y) { (a, b) } else { (b, a) };
        let mut next = self.stored().clone();
        if let Some(head) = next.get_mut(&younger) {
            head.belongs.add(older, now.mark);
        }

        Ok(next)
    }

    pub(crate) fn save(
        &mut self,
        store: &Store,
        at: Stamp,
        next: HeadMap,
        stale: Stale,
    ) -> Result<(), ServiceError> {
        self.docs.save(store, at, next, stale)?;
        self.read_as_one();

        Ok(())
    }

    /// The projects with those joined into them: the oldest gives id, birth and deletion, the
    /// name is the latest given to any of them.
    fn read_as_one(&mut self) {
        let all: Vec<Project> = self.docs.all().values().cloned().collect();
        self.roots = roots(&all);

        let mut view: Vec<Project> = all
            .iter()
            .filter(|p| self.root(p.id) == p.id)
            .cloned()
            .collect();
        for shown in &mut view {
            for part in all.iter().filter(|p| self.root(p.id) == shown.id) {
                shown.name = shown.name.join(&part.name);
            }
        }
        view.sort_by_key(age);
        self.view = view;
    }
}
