//! The session: owns the store, the projects and their VFX sheets, saves after every accepted
//! edit.
//!
//! ```text
//! page -> bridge -> Session -> Store  (<data>/kopf-<id>.yaml, vfx-<id>.yaml, einstellungen.yaml, ...)
//!                      ├────> Heads   the projects: name, deleted, joined (`head.rs`)
//!                      └────> Sheets  klappe_datenblatt::Sheet (rules), one shown per project
//! ```
//! Projects that were joined (LF-05) read as one; `Sheets` holds what is stored and what every
//! page and export sees; an edit of the view is written back to the stored sheets.
//! Every call of the module works on the current project; opening another one switches it.

use std::collections::BTreeMap;
use std::path::Path;

use companion_store::Store;
use klappe_datenblatt::{day_ids, DeviceId, Mark, Now, Sheet, Stamp};
use uuid::Uuid;

use crate::clock::Clock;
use crate::docs::Stale;
use crate::error::ServiceError;
use crate::head::{HeadMap, Heads, Project};
use crate::i18n::{Catalogue, Language};
use crate::licht::Light;
use crate::memo::{self, Memo};
use crate::prefs::Prefs;
use crate::trash::Seen;
use crate::vfx::{SheetMap, Sheets, VfxDoc};
use crate::{old, AutoCopy};
use serde::{Deserialize, Serialize};

/// This installation's id; not part of a backup.
#[derive(Debug, Serialize, Deserialize)]
struct OwnId {
    id: DeviceId,
}

impl Memo for OwnId {
    const DOC: &'static str = "geraet-id";
}

/// The one door for every page.
#[derive(Debug)]
pub struct Session {
    store: Store,
    heads: Heads,
    sheets: Sheets,
    /// Documents of an older schema that could not be read or moved; kept on disk.
    old: old::Left,
    /// The project the calls work on; `None` on a device without a project.
    current: Option<Uuid>,
    device: DeviceId,
    /// The highest mark of all projects, sheets and the modules' documents: the next edit's mark
    /// goes above it.
    high: Mark,
    /// Names of the modules' documents that could not be read at the start (`project_file`).
    damaged: Vec<String>,
    clock: Box<dyn Clock>,
    /// The device's language, as the platform names it; shown while the person chose none.
    device_lang: Language,
    /// The texts in the language shown: the person's choice, else the device's
    /// (`Language::pick`). The only catalogue of the app.
    catalogue: Catalogue,
    pub(crate) prefs: Prefs,
    /// When this device saw each deletion (`papierkorb.yaml`).
    pub(crate) seen: Seen,
    /// The light module (`licht.yaml`); it belongs to no project.
    pub(crate) light: Light,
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
        let old = old::migrate(&store, clock.now())?;
        let heads = Heads::load(&store)?;
        let sheets = Sheets::load(&store, clock.now(), &heads)?;

        let device = device_id(&store)?;
        let high = sheets.high().max(heads.high());
        // The person's choices are not worth a failed start: unreadable ones give the defaults.
        let prefs: Prefs = memo::read_or_default(&store);
        let catalogue = Catalogue::new(Language::pick(&prefs.language, device_lang))?;
        let seen = Seen::load(&store);
        let light = Light::load(&store, clock.now().timestamp().as_second());

        let mut session = Self {
            store,
            heads,
            sheets,
            old,
            current: None,
            device,
            high,
            damaged: Vec::new(),
            clock,
            device_lang,
            catalogue,
            prefs,
            seen,
            light,
        };
        // A join that broke off between its two documents is done now.
        session.follow_roots();
        // The project used last is open again, unless "Kein Projekt" was chosen.
        if !session.prefs.none {
            session.current = session.ordered().first().map(|s| s.id);
        }
        session.look_through::<companion_licht::Material>();
        session.look_through::<klappe_sucher::Sheet>();
        // A failed safety copy is no reason to refuse the data.
        if let Err(e) = session.auto_backup(AutoCopy::Daily) {
            eprintln!("safety copy not written: {e}");
        }
        session.record_deletions();
        session.purge();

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
            .unwrap_or(self.sheets.blank())
    }

    pub(crate) fn sheet_of(&self, id: Uuid) -> Option<&Sheet> {
        self.sheets.of(id)
    }

    /// The projects of the device.
    pub(crate) fn heads(&self) -> &Heads {
        &self.heads
    }

    /// The sheets of all projects as shown, deleted projects too.
    pub(crate) fn view(&self) -> &[Sheet] {
        self.sheets.view()
    }

    /// The projects that are not deleted, each with its sheet.
    pub(crate) fn living(&self) -> impl Iterator<Item = (&Project, &Sheet)> {
        let living = self.heads.living();

        living.filter_map(|p| Some((p, self.sheet_of(p.id)?)))
    }

    /// The VFX documents of all projects: what a backup holds and a merge joins.
    pub(crate) fn sheet_docs(&self) -> &SheetMap {
        self.sheets.stored()
    }

    /// Whether the project has a VFX document that cannot be read.
    pub(crate) fn sheet_unreadable(&self, id: Uuid) -> bool {
        self.sheets.is_unreadable(id)
    }

    /// The stored sheets of the project, several where devices began them apart.
    pub(crate) fn parts(&self, project: Uuid) -> &[Sheet] {
        self.sheets.parts(self.heads.root(project))
    }

    /// The name of the project open; empty without one.
    pub(crate) fn project_name(&self) -> &str {
        let head = self.current.and_then(|id| self.heads.of(id));

        head.map_or("", |p| &p.name.v)
    }

    /// The second of the highest mark: a clock behind it is wrong.
    pub(crate) fn high_secs(&self) -> i64 {
        self.high.secs()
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

    /// Names of the documents that could not be read and were left untouched.
    pub(crate) fn unreadable(&self) -> Vec<String> {
        let all = [
            self.heads.unreadable(),
            self.sheets.unreadable(),
            &self.old.unreadable,
            &self.damaged,
        ];

        all.concat()
    }

    /// Names of the documents of an older schema that are sound but not moved yet.
    pub(crate) fn unmoved(&self) -> &[String] {
        &self.old.unmoved
    }

    /// The first document of a project that nobody knows the content of, if there is one.
    pub(crate) fn unknown(&self) -> Option<String> {
        let first = self.unreadable().into_iter().next();

        first.or_else(|| self.unmoved().first().cloned())
    }

    pub(crate) fn store(&self) -> &Store {
        &self.store
    }

    pub(crate) fn now(&self) -> Stamp {
        self.clock.now()
    }

    /// The device's UTC offset in seconds at the instant `unix_secs`.
    pub(crate) fn offset_at(&self, unix_secs: i64) -> i32 {
        self.clock.offset_at(unix_secs)
    }

    /// Keeps the marks of later edits above `mark`, after a write that is no project's.
    pub(crate) fn note_mark(&mut self, mark: Mark) {
        self.high = self.high.max(mark);
    }

    /// Names a module's document that cannot be read, until it is written anew.
    pub(crate) fn note_damaged(&mut self, name: String) {
        self.damaged.push(name);
    }

    pub(crate) fn note_sound(&mut self, name: &str) {
        self.damaged.retain(|n| n != name);
    }

    /// The moment of the next edit, its mark above every mark the device holds.
    pub(crate) fn next_now(&self) -> Now {
        let stamp = self.clock.now();
        let mark = Mark::after(self.high, stamp.timestamp().as_second(), self.device);

        Now { stamp, mark }
    }

    /// Takes over the projects and their sheets from outside (an import) and keeps the marks of
    /// later edits above everything in them. Only a document that differs is written; `Remove`
    /// also removes the documents that are in neither list.
    pub(crate) fn replace_projects(
        &mut self,
        heads: HeadMap,
        sheets: SheetMap,
        stale: Stale,
    ) -> Result<(), ServiceError> {
        let at = self.clock.now();
        // All is written first, the heads last: if it breaks off, every project here is still
        // there and none is shown without its data. The marks count at once, as the next edit
        // must be newer all the same.
        let mut all = self.sheets.stored().clone();
        all.extend(sheets.clone());
        self.sheets
            .save(&self.store, at, all, Stale::Keep, &self.heads)?;
        self.note_mark(self.sheets.high());
        let mut all = self.heads.stored().clone();
        all.extend(heads.clone());
        self.heads.save(&self.store, at, all, Stale::Keep)?;
        self.note_mark(self.heads.high());

        self.heads.save(&self.store, at, heads, stale)?;
        self.sheets
            .save(&self.store, at, sheets, stale, &self.heads)?;
        self.follow_roots();
        self.saved(self.heads.high().max(self.sheets.high()));
        // "Kein Projekt" stays: the import opens nothing the person did not choose.
        let lost = self.current.is_some_and(|id| !self.is_shown(id));
        if lost || (self.current.is_none() && !self.prefs.none) {
            self.current = self.ordered().first().map(|s| s.id);
        }

        Ok(())
    }

    /// Removes the VFX documents, then the heads of the projects. That of `root`, which holds the
    /// deletion, goes last: without it one joined into it would be in sight again.
    pub(crate) fn drop_docs(&mut self, root: Uuid, ids: &[Uuid]) -> Result<(), ServiceError> {
        let at = self.clock.now();
        let mut sheets = self.sheets.stored().clone();
        sheets.retain(|id, _| !ids.contains(id));
        self.sheets
            .save(&self.store, at, sheets.clone(), Stale::Remove, &self.heads)?;
        let mut heads = self.heads.stored().clone();
        heads.retain(|id, _| *id == root || !ids.contains(id));
        self.heads
            .save(&self.store, at, heads.clone(), Stale::Remove)?;
        heads.remove(&root);
        self.heads.save(&self.store, at, heads, Stale::Remove)?;

        // With its head still there `root` had an empty sheet held.
        self.sheets
            .save(&self.store, at, sheets, Stale::Keep, &self.heads)
    }

    /// Adds a project made here and saves it. The head goes last: a document without one shows
    /// nowhere, so a try that broke off is simply done again.
    pub(crate) fn push_project(
        &mut self,
        head: Project,
        sheet: Sheet,
        now: Now,
    ) -> Result<(), ServiceError> {
        let id = head.id;
        self.save_sheets(id, VfxDoc::new(vec![sheet]), now.mark)?;

        let mut heads = self.heads.stored().clone();
        heads.insert(id, head);
        self.save_heads(heads, now.mark)
    }

    /// Runs `change` on a copy of the project's head and saves it.
    pub(crate) fn edit_head(
        &mut self,
        id: Uuid,
        change: impl FnOnce(&mut Project, Now),
    ) -> Result<(), ServiceError> {
        let now = self.next_now();
        let mut heads = self.heads.stored().clone();
        change(heads.get_mut(&id).ok_or(ServiceError::NoProject)?, now);

        self.save_heads(heads, now.mark)
    }

    /// Joins two projects: from now on they read as one, under the older's id.
    pub(crate) fn join_heads(&mut self, a: Uuid, b: Uuid) -> Result<(), ServiceError> {
        let now = self.next_now();
        let next = self.heads.joined(a, b, now)?;
        self.save_heads(next, now.mark)?;
        self.follow_roots();

        Ok(())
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

    /// `edit` on the project `id` as shown.
    pub(crate) fn edit_in<T>(
        &mut self,
        id: Uuid,
        change: impl FnOnce(&mut Sheet, Now) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let now = self.next_now();
        let before = self.sheet_of(id).ok_or(ServiceError::NoProject)?.clone();
        let mut after = before.clone();
        let out = change(&mut after, now)?;

        let next = self.sheets.edited(id, &before, &after);
        self.save_sheets(id, next, now.mark)?;

        Ok(out)
    }

    /// The id a project or day is shown under: its own, or the older one it was joined into.
    fn shown_ids(&self) -> impl Fn(Uuid) -> Uuid {
        let sheets = self.sheets.stored().values();
        let mut ids: BTreeMap<Uuid, Uuid> = sheets.flat_map(|d| day_ids(&d.sheets)).collect();
        let heads = self.heads.stored().keys();
        ids.extend(heads.map(|id| (*id, self.heads.root(*id))));

        move |id| ids.get(&id).copied().unwrap_or(id)
    }

    /// A project or day that was joined into an older one is shown under the older's id: the
    /// project in use and what was used last follow, so the app does not open another one.
    fn follow_roots(&mut self) {
        let at = self.clock.now();
        if let Err(e) = self.sheets.follow(&self.store, at, &self.heads) {
            eprintln!("sheets of a joined project stay apart: {e}");
        }
        let to = self.shown_ids();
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
        self.join_light_looks(&to);
        self.join_finders(&to);
        self.join_stills(&to);
        if next == self.prefs {
            return;
        }

        if let Err(e) = self.save_prefs(next) {
            eprintln!("einstellungen.yaml not written: {e}");
        }
    }

    /// Saves the heads, then keeps the marks of later edits above `high` and notes new deletions.
    /// A write that fails leaves the memory as it was.
    fn save_heads(&mut self, next: HeadMap, high: Mark) -> Result<(), ServiceError> {
        let at = self.clock.now();
        self.heads.save(&self.store, at, next, Stale::Keep)?;
        self.sheets.show(at, &self.heads);
        self.saved(high);

        Ok(())
    }

    /// Saves the project's VFX document; otherwise as `save_heads`.
    pub(crate) fn save_sheets(
        &mut self,
        id: Uuid,
        next: VfxDoc,
        high: Mark,
    ) -> Result<(), ServiceError> {
        let at = self.clock.now();
        self.sheets.put(&self.store, at, id, next, &self.heads)?;
        self.saved(high);

        Ok(())
    }

    fn saved(&mut self, high: Mark) {
        self.high = self.high.max(high);
        self.record_deletions();
    }
}

/// This device's id: read from the data folder, or made once and saved there. One that cannot be
/// read is made anew: to the others this is then one more device, whose entries join as ever. The
/// photos and voice notes not uploaded yet stay here: each device uploads only its own.
fn device_id(store: &Store) -> Result<DeviceId, ServiceError> {
    match memo::read::<OwnId>(store) {
        Ok(Some(own)) => return Ok(own.id),
        Ok(None) => {}
        Err(e) => eprintln!("{}.yaml unreadable, a new id: {e}", OwnId::DOC),
    }

    let id = DeviceId::new(Uuid::new_v4().as_fields().0);
    memo::write(store, &OwnId { id })?;

    Ok(id)
}
