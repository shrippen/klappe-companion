//! A file of the outbox kept with an entry that names it, the same way for every module.
//!
//! ```text
//! copy into the media ─► save the entry ─┬─► saved:  the outbox file goes
//!                                        └─► failed: the copies go, the outbox file stays
//! ```
//! So no entry names a file that was never kept, and a failure loses nothing.

use companion_store::Store;

use crate::error::ServiceError;
use crate::session::Session;

/// The media files made for an entry about to be saved.
pub(crate) struct Keeping<'a> {
    store: Store,
    outbox_file: &'a str,
    made: Vec<String>,
}

impl Keeping<'_> {
    /// Copies the outbox file into the media as `name`.
    pub(crate) fn file(&mut self, name: &str) -> Result<(), ServiceError> {
        self.made.push(name.to_string());

        Ok(self.store.keep_media(self.outbox_file, name)?)
    }

    /// A second file made from it.
    pub(crate) fn made(&mut self, name: &str, bytes: &[u8]) -> Result<(), ServiceError> {
        self.made.push(name.to_string());

        Ok(self.store.put_media(name, bytes)?)
    }
}

impl Session {
    /// Runs `save`, which keeps `outbox_file` and saves the entry that names it.
    pub(crate) fn keeping<T>(
        &mut self,
        outbox_file: &str,
        save: impl FnOnce(&mut Self, &mut Keeping) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let mut keeping = Keeping {
            store: self.store().clone(),
            outbox_file,
            made: Vec::new(),
        };
        let saved = save(self, &mut keeping);

        // What stays behind in either case is harmless.
        if saved.is_ok() {
            let _ = keeping.store.drop_outbox(outbox_file);
        } else {
            for name in &keeping.made {
                let _ = keeping.store.forget_media(name);
            }
        }

        saved
    }
}
