//! The session: owns the store and the sheets of all projects, saves after every accepted
//! edit.
//!
//! ```text
//! page -> bridge -> Session -> Store  (<data>/project-<id>.yaml each, prefs.yaml, <outbox>/...)
//!                      └────> klappe_datenblatt::Sheet (rules), one per project
//! ```
//! Projects that were joined (LF-05) are stored apart and read as one: `sheets` is what is
//! stored, `view` what every page and export sees; an edit of the view is written back to
//! the stored projects (`write_back`).
//! Every call of the module works on the current project; opening another one switches it.

use std::path::Path;

use companion_store::Store;
use klappe_datenblatt::{
    check_schema, read_as_one, view_ids, write_back, DeviceId, Mark, Now, Sheet, Stamp,
};
use serde_norway::Value;
use uuid::Uuid;

use crate::clock::Clock;
use crate::error::ServiceError;
use crate::i18n::{Catalogue, Language};
use crate::prefs::{self, Prefs};
use crate::vfx::AutoCopy;

/// Documents of the projects: `project-<id>`.
const PROJECT_PREFIX: &str = "project-";
/// Name of the document that holds this device's id; it is not part of a backup.
const DEVICE_DOC: &str = "device";

/// The id a stored project or day is shown under: its own, or the older one it was joined
/// into (`view_ids`). One answer for the session and the sync.
pub(crate) fn shown_ids(sheets: &[Sheet]) -> impl Fn(Uuid) -> Uuid {
    let ids = view_ids(sheets);
    move |id| ids.get(&id).copied().unwrap_or(id)
}

/// Name of a project's document in the data folder.
fn doc_name(id: Uuid) -> String {
    format!("{PROJECT_PREFIX}{id}")
}

/// The one door for every page.
#[derive(Debug)]
pub struct Session {
    store: Store,
    /// Every project of the device as stored, deleted ones too (they are hidden, not
    /// removed), joined ones apart.
    sheets: Vec<Sheet>,
    /// The projects as shown: each project with those joined into it (`read_as_one`).
    view: Vec<Sheet>,
    /// The project the calls work on; `None` on a device without a project.
    current: Option<Uuid>,
    /// What `sheet()` shows while there is no project: empty, never saved.
    blank: Sheet,
    device: DeviceId,
    /// The highest mark of all sheets: the next edit's mark goes above it.
    high: Mark,
    clock: Box<dyn Clock>,
    /// The device's language, as the platform names it; shown while the person chose none.
    device_lang: Language,
    /// The texts in the language shown: the person's choice, else the device's
    /// (`Language::pick`). The only catalogue of the app.
    catalogue: Catalogue,
    pub(crate) prefs: Prefs,
    /// Names of the project documents that could not be read; kept on disk, copied aside
    /// before a write replaces one.
    unreadable: Vec<String>,
}

impl Session {
    /// Opens the folders and loads the projects; a fresh device has none. `device_lang` is
    /// the device's language, shown while the person chose none.
    pub fn open(
        data: &Path,
        outbox: &Path,
        clock: Box<dyn Clock>,
        device_lang: Language,
    ) -> Result<Self, ServiceError> {
        let store = Store::open(data, outbox)?;
        let (sheets, unreadable) = load_all(&store)?;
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
        let prefs: Prefs = store
            .load(prefs::DOC)
            .unwrap_or_else(|e| {
                eprintln!("prefs.yaml unreadable, using the defaults: {e}");
                None
            })
            .unwrap_or_default();
        let catalogue = Catalogue::new(Language::pick(&prefs.language, device_lang))?;

        let mut session = Self {
            store,
            view: read_as_one(&sheets),
            sheets,
            current: None,
            blank,
            device,
            high,
            clock,
            device_lang,
            catalogue,
            prefs,
            unreadable,
        };
        session.current = session.ordered().first().map(|s| s.id);
        // A failed safety copy is no reason to refuse the data.
        if let Err(e) = session.auto_backup(AutoCopy::Daily) {
            eprintln!("safety copy not written: {e}");
        }

        Ok(session)
    }

    /// The language the texts are in.
    pub fn language(&self) -> Language {
        self.catalogue.language()
    }

    /// Puts the texts into the language the preferences ask for, after they changed.
    pub(crate) fn follow_prefs(&mut self) -> Result<(), ServiceError> {
        let lang = Language::pick(&self.prefs.language, self.device_lang);
        if lang == self.language() {
            return Ok(());
        }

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
        self.view.iter().find(|s| s.id == id)
    }

    /// All projects as shown, deleted ones too.
    pub(crate) fn view(&self) -> &[Sheet] {
        &self.view
    }

    /// All projects as stored: what a backup holds and a merge joins.
    pub(crate) fn stored(&self) -> &[Sheet] {
        &self.sheets
    }

    pub(crate) fn device(&self) -> DeviceId {
        self.device
    }

    pub(crate) fn current(&self) -> Option<Uuid> {
        self.current
    }

    pub(crate) fn set_current(&mut self, id: Option<Uuid>) {
        self.current = id;
    }

    pub(crate) fn unreadable(&self) -> &[String] {
        &self.unreadable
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
        let high = sheets.iter().map(Sheet::high).max().unwrap_or(Mark::ZERO);
        self.save_and_take(sheets, high, stale)?;
        self.follow_roots();
        if self.current.is_none_or(|id| !self.is_shown(id)) {
            self.current = self.ordered().first().map(|s| s.id);
        }

        Ok(())
    }

    /// Adds a project made here and saves it.
    pub(crate) fn push_sheet(&mut self, sheet: Sheet, now: Now) -> Result<(), ServiceError> {
        let mut next = self.sheets.clone();
        next.push(sheet);

        self.save_and_take(next, now.mark, Stale::Keep)
    }

    pub(crate) fn find_text(&self, key: &str) -> Option<&str> {
        self.catalogue.find(key)
    }

    pub(crate) fn decimal_sign(&self) -> &'static str {
        self.catalogue.decimal_sign()
    }

    /// The text for `key` in the language shown, or the key itself.
    pub fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.catalogue.text(key)
    }

    #[cfg(test)]
    pub(crate) fn put_text(&mut self, key: &str, text: &str) {
        self.catalogue.put(key, text);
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

    /// `edit` on the project `id` as shown; only the stored projects the edit changed are
    /// written.
    pub(crate) fn edit_in<T>(
        &mut self,
        id: Uuid,
        change: impl FnOnce(&mut Sheet, Now) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let now = self.next_now();
        let before = self.sheet_of(id).ok_or(ServiceError::NoProject)?.clone();
        let mut after = before.clone();
        let out = change(&mut after, now)?;

        let mut next = self.sheets.clone();
        write_back(&mut next, &before, &after);
        self.save_and_take(next, now.mark, Stale::Keep)?;

        Ok(out)
    }

    /// Joins entries: `change` works on a copy of the stored projects (not read as one).
    pub(crate) fn change_stored<T>(
        &mut self,
        change: impl FnOnce(&mut Vec<Sheet>, Now) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let now = self.next_now();
        let mut next = self.sheets.clone();
        let out = change(&mut next, now)?;
        self.save_and_take(next, now.mark, Stale::Keep)?;
        self.follow_roots();

        Ok(out)
    }

    /// A project or day that was joined into an older one is shown under the older's id: the
    /// project in use and what was used last follow, so the app does not open another one.
    fn follow_roots(&mut self) {
        let to = shown_ids(&self.sheets);
        self.current = self.current.map(&to);

        let mut next = self.prefs.clone();
        next.recent.clear();
        for id in self.prefs.recent.iter().map(|id| to(*id)) {
            if !next.recent.contains(&id) {
                next.recent.push(id);
            }
        }
        next.days = self
            .prefs
            .days
            .iter()
            .map(|(p, d)| (to(*p), to(*d)))
            .collect();
        if next == self.prefs {
            return;
        }

        if let Err(e) = self.save_prefs(next) {
            eprintln!("prefs.yaml not written: {e}");
        }
    }

    /// Before a write of the documents of `ids`: one that was skipped as unreadable is
    /// copied unchanged into `auto/` first, then it counts as replaced. A failed copy
    /// refuses the write.
    fn keep_unreadable(&mut self, ids: impl Iterator<Item = Uuid>) -> Result<(), ServiceError> {
        let at = self.clock.now().local();
        for id in ids {
            let name = doc_name(id);
            if !self.unreadable.contains(&name) {
                continue;
            }

            let file = format!(
                "unreadable-{name}-{}-{:02}{:02}{:02}.yaml",
                at.date(),
                at.hour(),
                at.minute(),
                at.second()
            );
            self.store.copy_to_auto(&name, &file)?;
            self.unreadable.retain(|n| *n != name);
        }

        Ok(())
    }

    /// The one step every write of projects goes through (an edit, an import, a new
    /// project): copies an unreadable document aside before it is replaced, saves the
    /// stored projects that differ from `next`, with `Stale::Remove` removes the files of
    /// those not in `next`, then takes `next` over and keeps the marks of later edits above
    /// `high`. A write that fails leaves the memory as it was.
    fn save_and_take(
        &mut self,
        next: Vec<Sheet>,
        high: Mark,
        stale: Stale,
    ) -> Result<(), ServiceError> {
        self.keep_unreadable(next.iter().map(|s| s.id))?;
        for sheet in &next {
            if self.sheets.iter().find(|s| s.id == sheet.id) != Some(sheet) {
                self.store.save(&doc_name(sheet.id), sheet)?;
            }
        }
        if stale == Stale::Remove {
            for old in self
                .sheets
                .iter()
                .filter(|o| !next.iter().any(|s| s.id == o.id))
            {
                self.store.remove(&doc_name(old.id))?;
            }
        }

        self.high = self.high.max(high);
        self.view = read_as_one(&next);
        self.sheets = next;

        Ok(())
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

/// Reads the saved projects. A document that cannot be read (damaged, another schema than
/// this app knows) is skipped and left on disk as it is; its name is returned beside the
/// projects, so one bad file does not lock the rest.
fn load_all(store: &Store) -> Result<(Vec<Sheet>, Vec<String>), ServiceError> {
    let mut sheets = Vec::new();
    let mut unreadable = Vec::new();
    for name in store.names(PROJECT_PREFIX)? {
        match read_project(store, &name) {
            Ok(Some(sheet)) => sheets.push(sheet),
            Ok(None) => {}
            Err(e) => {
                eprintln!("{name} unreadable, skipped and kept: {e}");
                unreadable.push(name);
            }
        }
    }

    Ok((sheets, unreadable))
}

/// One project document; another schema than this app knows is refused before parsing.
fn read_project(store: &Store, name: &str) -> Result<Option<Sheet>, ServiceError> {
    let Some(doc) = store.load::<Value>(name)? else {
        return Ok(None);
    };
    check_schema(doc.get("schema").and_then(Value::as_u64))?;

    let sheet: Sheet = serde_norway::from_value(doc)?;
    // Read is read up: an older schema is written as the current one (LF-18: focus text to
    // a distance where it reads as one).
    Ok(Some(sheet.read_up()?))
}
