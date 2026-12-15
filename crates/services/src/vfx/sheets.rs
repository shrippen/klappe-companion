//! The VFX data of the session, per project: as stored, as shown, and the documents that could
//! not be read. Saving goes through here, so a write that fails leaves the memory as it was.
//!
//! ```text
//! <data>/vfx-<project>.yaml   schema, sheets: [ … ]   several where devices began them apart
//! view                        one sheet per project (`read_as_one`), under the project's id
//! ```

use std::collections::BTreeMap;

use companion_store::Store;
use klappe_datenblatt::{
    check_schema, merge_sheets, read_as_one, write_back, Mark, Now, Sheet, Stamp, SCHEMA,
};
use serde::{Deserialize, Serialize};
use serde_norway::Value;
use uuid::Uuid;

use crate::docs::{Doc, Docs, Stale};
use crate::error::ServiceError;
use crate::head::Heads;

/// A project's VFX document: the same content as a device file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct VfxDoc {
    schema: u32,
    pub(crate) sheets: Vec<Sheet>,
}

impl VfxDoc {
    pub(crate) fn new(sheets: Vec<Sheet>) -> Self {
        Self {
            schema: SCHEMA,
            sheets,
        }
    }

    /// Both as one document: a sheet in both is merged.
    pub(crate) fn merge(&self, other: &Self) -> Self {
        Self::new(merge_sheets(&self.sheets, &other.sheets))
    }

    pub(crate) fn high(&self) -> Mark {
        let marks = self.sheets.iter().map(Sheet::high);

        marks.max().unwrap_or(Mark::ZERO)
    }
}

impl Doc for VfxDoc {
    const PREFIX: &'static str = "vfx-";

    fn read(doc: Value) -> Result<Self, ServiceError> {
        check_schema(doc.get("schema").and_then(Value::as_u64))?;
        let doc: Self = serde_norway::from_value(doc)?;
        let sheets: Result<Vec<Sheet>, _> = doc.sheets.into_iter().map(Sheet::read_up).collect();

        Ok(Self::new(sheets?))
    }
}

pub(crate) type SheetMap = BTreeMap<Uuid, VfxDoc>;

#[derive(Debug)]
pub(crate) struct Sheets {
    docs: Docs<VfxDoc>,
    /// One sheet per project shown, deleted projects too, the oldest project first.
    view: Vec<Sheet>,
    /// What the session shows while there is no project: empty, never saved.
    blank: Sheet,
}

/// An empty sheet that is older than every edit.
fn blank(at: Stamp) -> Sheet {
    Sheet::new(Now {
        stamp: at,
        mark: Mark::ZERO,
    })
}

impl Sheets {
    pub(crate) fn load(store: &Store, at: Stamp, heads: &Heads) -> Result<Self, ServiceError> {
        let mut sheets = Self {
            docs: Docs::load(store)?,
            view: Vec::new(),
            blank: blank(at),
        };
        sheets.show(at, heads);

        Ok(sheets)
    }

    pub(crate) fn stored(&self) -> &SheetMap {
        self.docs.all()
    }

    pub(crate) fn view(&self) -> &[Sheet] {
        &self.view
    }

    pub(crate) fn blank(&self) -> &Sheet {
        &self.blank
    }

    pub(crate) fn unreadable(&self) -> &[String] {
        self.docs.unreadable()
    }

    /// The project `id` as shown; none while its document cannot be read.
    pub(crate) fn of(&self, id: Uuid) -> Option<&Sheet> {
        self.view.iter().find(|s| s.id == id)
    }

    /// The stored sheets of the project shown as `id`.
    pub(crate) fn parts(&self, id: Uuid) -> &[Sheet] {
        self.docs.of(id).map_or(&[], |doc| &doc.sheets)
    }

    pub(crate) fn high(&self) -> Mark {
        let marks = self.docs.all().values().map(VfxDoc::high);

        marks.max().unwrap_or(Mark::ZERO)
    }

    /// The project's document with the edit `before` -> `after` of its shown sheet.
    pub(crate) fn edited(&self, id: Uuid, before: &Sheet, after: &Sheet) -> VfxDoc {
        let mut sheets = self.parts(id).to_vec();
        write_back(&mut sheets, before, after);

        VfxDoc::new(sheets)
    }

    pub(crate) fn save(
        &mut self,
        store: &Store,
        at: Stamp,
        next: SheetMap,
        stale: Stale,
        heads: &Heads,
    ) -> Result<(), ServiceError> {
        self.docs.save(store, at, next, stale)?;
        self.show(at, heads);

        Ok(())
    }

    /// Saves the project's document.
    pub(crate) fn put(
        &mut self,
        store: &Store,
        at: Stamp,
        id: Uuid,
        doc: VfxDoc,
        heads: &Heads,
    ) -> Result<(), ServiceError> {
        self.docs.put(store, at, id, doc)?;
        self.show(at, heads);

        Ok(())
    }

    /// The sheets of a project joined into an older one go into that one's document, then its own
    /// document goes. What fails is joined at the next start.
    pub(crate) fn follow(
        &mut self,
        store: &Store,
        at: Stamp,
        heads: &Heads,
    ) -> Result<(), ServiceError> {
        let mut next = self.docs.all().clone();
        let joined = self
            .docs
            .all()
            .iter()
            .filter(|(id, _)| heads.root(**id) != **id);
        for (id, doc) in joined {
            let root = heads.root(*id);
            if self.docs.is_unreadable(root) {
                continue;
            }
            let both = next
                .get(&root)
                .map_or_else(|| doc.clone(), |d| d.merge(doc));
            next.insert(root, both);
            next.remove(id);
        }

        self.save(store, at, next, Stale::Remove, heads)
    }

    /// Makes the view anew: after a write, or when the heads changed. A project without a document has an empty sheet, held but not
    /// written before the first edit.
    pub(crate) fn show(&mut self, at: Stamp, heads: &Heads) {
        self.view.clear();
        for head in heads.view() {
            if self.docs.is_unreadable(head.id) {
                continue;
            }
            if self.parts(head.id).is_empty() {
                self.docs.hold(head.id, VfxDoc::new(vec![blank(at)]));
            }
            let Some(mut sheet) = read_as_one(self.parts(head.id)) else {
                continue;
            };
            sheet.id = head.id;
            self.view.push(sheet);
        }
    }
}
