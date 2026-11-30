//! The session: owns the store and the sheet in use, saves after every accepted edit.
//!
//! ```text
//! page -> bridge -> Session -> Store  (<data>/vfx.yaml, <outbox>/...)
//!                      └────> vfx::Sheet (rules)
//! ```

use std::path::Path;

use companion_store::Store;
use companion_vfx::{Sheet, Stamp, VfxError, SCHEMA};
use serde_yaml_ng::Value;

use crate::clock::Clock;
use crate::error::ServiceError;
use crate::i18n::{Catalogue, Language};
use crate::prefs::{self, Prefs};

/// Name of the sheet's document in the data folder.
const DOC: &str = "vfx";

/// The one door for every page.
#[derive(Debug)]
pub struct Session {
    store: Store,
    sheet: Sheet,
    clock: Box<dyn Clock>,
    catalogue: Catalogue,
    pub(crate) prefs: Prefs,
}

impl Session {
    /// Opens the folders and loads the sheet, or starts an empty one and saves it.
    pub fn open(
        data: &Path,
        outbox: &Path,
        clock: Box<dyn Clock>,
        lang: Language,
    ) -> Result<Self, ServiceError> {
        let store = Store::open(data, outbox)?;
        let loaded = load(&store)?;
        let fresh = loaded.is_none();
        let sheet = loaded.unwrap_or_else(|| Sheet::new(""));
        if fresh {
            store.save(DOC, &sheet)?;
        }

        let prefs = store.load(prefs::DOC)?.unwrap_or_default();

        Ok(Self {
            store,
            sheet,
            clock,
            catalogue: Catalogue::new(lang)?,
            prefs,
        })
    }

    pub fn set_language(&mut self, lang: Language) -> Result<(), ServiceError> {
        self.catalogue = Catalogue::new(lang)?;

        Ok(())
    }

    pub(crate) fn sheet(&self) -> &Sheet {
        &self.sheet
    }

    pub(crate) fn store(&self) -> &Store {
        &self.store
    }

    pub(crate) fn now(&self) -> Stamp {
        self.clock.now()
    }

    pub(crate) fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.catalogue.text(key)
    }

    /// Runs `change` on a copy and saves it; only a saved copy replaces the sheet, so a
    /// refused edit or a failed write leaves memory and file as they were.
    pub(crate) fn edit<T>(
        &mut self,
        change: impl FnOnce(&mut Sheet, Stamp) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let mut next = self.sheet.clone();
        let out = change(&mut next, self.clock.now())?;
        self.store.save(DOC, &next)?;
        self.sheet = next;

        Ok(out)
    }
}

/// Reads the saved sheet; another schema than this app knows is refused before parsing.
fn load(store: &Store) -> Result<Option<Sheet>, ServiceError> {
    let Some(doc) = store.load::<Value>(DOC)? else {
        return Ok(None);
    };

    let found = doc
        .get("schema")
        .and_then(Value::as_u64)
        .ok_or(VfxError::NoSchema)?;
    if found > u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooNew { found, max: SCHEMA }.into());
    }
    // Schema 1 predates the field template; nothing was released, so no migration.
    if found < u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooOld { found, min: SCHEMA }.into());
    }

    Ok(Some(serde_yaml_ng::from_value(doc)?))
}
