//! The session: owns the store and the sheets of all projects, saves after every accepted
//! edit.
//!
//! ```text
//! page -> bridge -> Session -> Store  (<data>/project-<id>.yaml each, prefs.yaml, <outbox>/...)
//!                      └────> vfx::Sheet (rules), one per project
//! ```
//! Every call of the module works on the current project; opening another one switches it.

use std::path::Path;

use companion_store::Store;
use companion_vfx::{check_schema, DeviceId, Mark, Now, Sheet, Stamp};
use serde_yaml_ng::Value;
use uuid::Uuid;

use crate::clock::Clock;
use crate::error::ServiceError;
use crate::i18n::{Catalogue, Language};
use crate::prefs::{self, Prefs};

/// Documents of the projects: `project-<id>`.
const PROJECT_PREFIX: &str = "project-";
/// Name of the document that holds this device's id; it is not part of a backup.
const DEVICE_DOC: &str = "device";

/// Name of a project's document in the data folder.
fn doc_name(id: Uuid) -> String {
    format!("{PROJECT_PREFIX}{id}")
}

/// The one door for every page.
#[derive(Debug)]
pub struct Session {
    store: Store,
    /// Every project of the device, deleted ones too (they are hidden, not removed).
    sheets: Vec<Sheet>,
    /// The project the calls work on; `None` on a device without a project.
    current: Option<Uuid>,
    /// What `sheet()` shows while there is no project: empty, never saved.
    blank: Sheet,
    device: DeviceId,
    /// The highest mark of all sheets: the next edit's mark goes above it.
    high: Mark,
    clock: Box<dyn Clock>,
    catalogue: Catalogue,
    pub(crate) prefs: Prefs,
}

impl Session {
    /// Opens the folders and loads the projects; a fresh device has none.
    pub fn open(
        data: &Path,
        outbox: &Path,
        clock: Box<dyn Clock>,
        lang: Language,
    ) -> Result<Self, ServiceError> {
        let store = Store::open(data, outbox)?;
        let sheets = load_all(&store)?;
        let blank = Sheet::new(
            "",
            Now {
                stamp: clock.now(),
                mark: Mark::ZERO,
            },
        );

        let device = device_id(&store)?;
        let high = sheets.iter().map(Sheet::high).max().unwrap_or(Mark::ZERO);
        // The person's choices are not worth a failed start: unreadable ones give the defaults.
        let prefs = store.load(prefs::DOC).unwrap_or_else(|e| {
            eprintln!("prefs.yaml unreadable, using the defaults: {e}");
            None
        });

        let mut session = Self {
            store,
            sheets,
            current: None,
            blank,
            device,
            high,
            clock,
            catalogue: Catalogue::new(lang)?,
            prefs: prefs.unwrap_or_default(),
        };
        session.current = session.ordered().first().map(|s| s.id);

        Ok(session)
    }

    pub fn set_language(&mut self, lang: Language) -> Result<(), ServiceError> {
        self.catalogue = Catalogue::new(lang)?;

        Ok(())
    }

    /// The current project's sheet; an empty one while there is no project.
    pub(crate) fn sheet(&self) -> &Sheet {
        self.current
            .and_then(|id| self.sheet_of(id))
            .unwrap_or(&self.blank)
    }

    pub(crate) fn sheet_of(&self, id: Uuid) -> Option<&Sheet> {
        self.sheets.iter().find(|s| s.id == id)
    }

    /// All projects, deleted ones too.
    pub(crate) fn sheets(&self) -> &[Sheet] {
        &self.sheets
    }

    pub(crate) fn current(&self) -> Option<Uuid> {
        self.current
    }

    pub(crate) fn set_current(&mut self, id: Option<Uuid>) {
        self.current = id;
    }

    pub(crate) fn store(&self) -> &Store {
        &self.store
    }

    pub(crate) fn now(&self) -> Stamp {
        self.clock.now()
    }

    /// The moment of the next edit, its mark above every mark the device holds.
    pub(crate) fn next_now(&self) -> Now {
        let stamp = self.clock.now();
        let mark = Mark::after(self.high, stamp.timestamp().as_second(), self.device);

        Now { stamp, mark }
    }

    /// Takes over the projects from outside (an import) and keeps the marks of later edits
    /// above everything in them. Only a project that differs is written; `Replace` also
    /// removes the files of the projects that are not in `sheets`.
    pub(crate) fn replace_sheets(
        &mut self,
        sheets: Vec<Sheet>,
        stale: Stale,
    ) -> Result<(), ServiceError> {
        for sheet in &sheets {
            if self.sheet_of(sheet.id) != Some(sheet) {
                self.store.save(&doc_name(sheet.id), sheet)?;
            }
        }
        if stale == Stale::Remove {
            for old in self
                .sheets
                .iter()
                .filter(|o| !sheets.iter().any(|s| s.id == o.id))
            {
                self.store.remove(&doc_name(old.id))?;
            }
        }

        let high = sheets.iter().map(Sheet::high).max().unwrap_or(Mark::ZERO);
        self.high = self.high.max(high);
        self.sheets = sheets;
        if self.current.is_none_or(|id| !self.is_shown(id)) {
            self.current = self.ordered().first().map(|s| s.id);
        }

        Ok(())
    }

    /// Adds a project made here and saves it.
    pub(crate) fn push_sheet(&mut self, sheet: Sheet, now: Now) -> Result<(), ServiceError> {
        self.store.save(&doc_name(sheet.id), &sheet)?;
        self.high = now.mark;
        self.sheets.push(sheet);

        Ok(())
    }

    pub(crate) fn find_text(&self, key: &str) -> Option<&str> {
        self.catalogue.find(key)
    }

    pub(crate) fn decimal_sign(&self) -> &'static str {
        self.catalogue.decimal_sign()
    }

    pub(crate) fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.catalogue.text(key)
    }

    /// Runs `change` on a copy of the current project and saves it; only a saved copy
    /// replaces the sheet, so a refused edit or a failed write leaves memory and file as
    /// they were. All changes of one edit carry one mark, above every mark the device holds.
    pub(crate) fn edit<T>(
        &mut self,
        change: impl FnOnce(&mut Sheet, Now) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let id = self.current.ok_or(ServiceError::NoProject)?;

        self.edit_in(id, change)
    }

    /// `edit` on the project `id`; only that project's document is written.
    pub(crate) fn edit_in<T>(
        &mut self,
        id: Uuid,
        change: impl FnOnce(&mut Sheet, Now) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let now = self.next_now();
        let at = self
            .sheets
            .iter()
            .position(|s| s.id == id)
            .ok_or(ServiceError::NoProject)?;
        let mut next = self.sheets[at].clone();
        let out = change(&mut next, now)?;
        self.store.save(&doc_name(id), &next)?;
        self.sheets[at] = next;
        self.high = now.mark;

        Ok(out)
    }
}

/// What an import does with the documents of projects it does not hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stale {
    Keep,
    Remove,
}

/// This device's id: read from the data folder, or made once and saved there.
fn device_id(store: &Store) -> Result<DeviceId, ServiceError> {
    if let Some(device) = store.load(DEVICE_DOC)? {
        return Ok(device);
    }

    let device = DeviceId::new(Uuid::new_v4().as_fields().0);
    store.save(DEVICE_DOC, &device)?;

    Ok(device)
}

/// Reads the saved projects; another schema than this app knows is refused before parsing.
fn load_all(store: &Store) -> Result<Vec<Sheet>, ServiceError> {
    let mut sheets = Vec::new();
    for name in store.names(PROJECT_PREFIX)? {
        let Some(doc) = store.load::<Value>(&name)? else {
            continue;
        };
        check_schema(doc.get("schema").and_then(Value::as_u64))?;
        sheets.push(serde_yaml_ng::from_value(doc)?);
    }

    Ok(sheets)
}
