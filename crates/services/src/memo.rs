//! The app's small files beside the projects: what the person chose, accounts and links, what this
//! phone did. Each is read and written here, so each has a schema number, and one that cannot be
//! read is never overwritten without a copy.
//!
//! ```text
//! konten.yaml   schema: 1 ─┐
//!               accounts:  ├─ read ─▶ Accounts ─ write ─▶ konten.yaml
//!                 …       ─┘                        └─ was unreadable: first to beiseite/konten-1.yaml
//! ```

use companion_store::Store;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::error::ServiceError;

/// The content of one small file. It stays on this phone, out of Android's backup and transfer
/// (`app/android/res/xml`), unless it is the person's; `tests/memo.rs` names those.
pub(crate) trait Memo: Serialize + DeserializeOwned {
    /// Its name in the data folder.
    const DOC: &'static str;
    /// Raised when the form changes; the older one is then read up here.
    const SCHEMA: u32 = 1;
}

/// A file as written.
#[derive(Debug, Serialize, Deserialize)]
struct Written<T> {
    schema: u32,
    #[serde(flatten)]
    content: T,
}

/// The file's content, none if it was never written. A later app's is an error: this one would lose
/// what it cannot read.
pub(crate) fn read<T: Memo>(store: &Store) -> Result<Option<T>, ServiceError> {
    let Some(written) = store.load::<Written<T>>(T::DOC)? else {
        return Ok(None);
    };
    if written.schema > T::SCHEMA {
        return Err(ServiceError::NewerFile {
            doc: T::DOC,
            schema: written.schema,
        });
    }

    Ok(Some(written.content))
}

/// One that cannot be read counts as empty and is logged: what it held can be given or found anew,
/// and an error here would leave no way to do that.
pub(crate) fn read_or_default<T: Memo + Default>(store: &Store) -> T {
    match read(store) {
        Ok(found) => found.unwrap_or_default(),
        Err(e) => {
            eprintln!("{}.yaml unreadable, starting over: {e}", T::DOC);
            T::default()
        }
    }
}

/// Changes the file as kept. One that cannot be read is an error and stays as it is: for a step that
/// is done again later and must not lose what is in it.
pub(crate) fn change<T: Memo + Default>(
    store: &Store,
    change: impl FnOnce(&mut T),
) -> Result<(), ServiceError> {
    let mut content: T = read(store)?.unwrap_or_default();
    change(&mut content);

    write(store, &content)
}

/// Writes the file anew; one that could not be read is copied aside first.
pub(crate) fn write<T: Memo>(store: &Store, content: &T) -> Result<(), ServiceError> {
    if read::<T>(store).is_err() {
        store.set_aside(T::DOC)?;
    }

    Ok(store.save(
        T::DOC,
        &Written {
            schema: T::SCHEMA,
            content,
        },
    )?)
}
