//! The session: owns the store and the sheet in use, saves after every accepted edit.
//!
//! ```text
//! page -> bridge -> Session -> Store  (<data>/vfx.yaml, <outbox>/...)
//!                      └────> vfx::Sheet (rules)
//! ```

use std::path::Path;

use companion_store::Store;
use companion_vfx::{check_schema, DeviceId, Mark, Now, Sheet, Stamp};
use serde_yaml_ng::Value;
use uuid::Uuid;

use crate::clock::Clock;
use crate::error::ServiceError;
use crate::i18n::{Catalogue, Language};
use crate::prefs::{self, Prefs};

/// Name of the sheet's document in the data folder.
const DOC: &str = "vfx";
/// Name of the document that holds this device's id; it is not part of a backup.
const DEVICE_DOC: &str = "device";

/// The one door for every page.
#[derive(Debug)]
pub struct Session {
    store: Store,
    sheet: Sheet,
    device: DeviceId,
    /// The highest mark of the sheet: the next edit's mark goes above it.
    high: Mark,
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

        let device = device_id(&store)?;
        let high = sheet.high();
        // The person's choices are not worth a failed start: unreadable ones give the defaults.
        let prefs = store.load(prefs::DOC).unwrap_or_else(|e| {
            eprintln!("prefs.yaml unreadable, using the defaults: {e}");
            None
        });
        let prefs = prefs.unwrap_or_default();

        Ok(Self {
            store,
            sheet,
            device,
            high,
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

    /// Takes over a sheet from outside (an import) and keeps the marks of later edits above
    /// everything in it.
    pub(crate) fn replace_sheet(&mut self, sheet: Sheet) -> Result<(), ServiceError> {
        self.store.save(DOC, &sheet)?;
        self.high = self.high.max(sheet.high());
        self.sheet = sheet;

        Ok(())
    }

    pub(crate) fn find_text(&self, key: &str) -> Option<&str> {
        self.catalogue.find(key)
    }

    pub(crate) fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.catalogue.text(key)
    }

    /// Runs `change` on a copy and saves it; only a saved copy replaces the sheet, so a
    /// refused edit or a failed write leaves memory and file as they were. All changes of
    /// one edit carry one mark, above every mark the sheet holds.
    pub(crate) fn edit<T>(
        &mut self,
        change: impl FnOnce(&mut Sheet, Now) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let stamp = self.clock.now();
        let mark = Mark::after(self.high, stamp.timestamp().as_second(), self.device);
        let mut next = self.sheet.clone();
        let out = change(&mut next, Now { stamp, mark })?;
        self.store.save(DOC, &next)?;
        self.sheet = next;
        self.high = mark;

        Ok(out)
    }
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

/// Reads the saved sheet; another schema than this app knows is refused before parsing.
fn load(store: &Store) -> Result<Option<Sheet>, ServiceError> {
    let Some(doc) = store.load::<Value>(DOC)? else {
        return Ok(None);
    };

    check_schema(doc.get("schema").and_then(Value::as_u64))?;

    Ok(Some(serde_yaml_ng::from_value(doc)?))
}
