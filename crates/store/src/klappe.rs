//! The copy of a linked Klappe project as last fetched: the project folder's files at their
//! paths. A new fetch is written beside the copy in use and takes its place only once it is
//! read, so an unreadable fetch never costs the last good copy.
//!
//! ```text
//! <data>/klappe/<id>.neu/   stage_klappe: the fetched files
//! <data>/klappe/<id>/       keep_klappe: <id>.neu takes its place; the old copy goes to
//! <data>/klappe/<id>.alt/   <id>.alt for the moment of the swap, then away (in use if the
//!                           swap was cut short)
//! ```

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::{check_name, io, write_synced, Store, StoreError};

const KLAPPE_DIR: &str = "klappe";
const STAGED_EXT: &str = "neu";
const OLD_EXT: &str = "alt";

impl Store {
    /// Writes the files of a fetched Klappe project beside the copy in use and returns their
    /// folder, to be read before `keep_klappe` puts it in use. Paths are relative and
    /// `/`-separated (`szenen/a.json`); one that would leave the folder is refused.
    pub fn stage_klappe(
        &self,
        id: &str,
        files: &[(String, Vec<u8>)],
    ) -> Result<PathBuf, StoreError> {
        let staged = self.klappe_path(id, Some(STAGED_EXT))?;
        remove_dir(&staged)?;

        // Half written (a full storage), it would only take room: it goes again.
        if let Err(e) = write_files(&staged, files) {
            remove_dir(&staged)?;
            return Err(e);
        }
        Ok(staged)
    }

    /// Puts the copy staged for `id` in use in place of the old one.
    pub fn keep_klappe(&self, id: &str) -> Result<(), StoreError> {
        let staged = self.klappe_path(id, Some(STAGED_EXT))?;
        let current = self.klappe_path(id, None)?;
        let old = self.klappe_path(id, Some(OLD_EXT))?;

        // Without `<id>/` an earlier swap was cut short: `<id>.alt/` is the copy in use.
        if current.is_dir() {
            remove_dir(&old)?;
            fs::rename(&current, &old).map_err(|source| io(&current, source))?;
        }
        fs::rename(&staged, &current).map_err(|source| io(&staged, source))?;

        remove_dir(&old)
    }

    /// The folder of the copy in use for `id`; `None` before the first one was kept.
    pub fn klappe_dir(&self, id: &str) -> Result<Option<PathBuf>, StoreError> {
        let current = self.klappe_path(id, None)?;
        let old = self.klappe_path(id, Some(OLD_EXT))?;

        Ok([current, old].into_iter().find(|dir| dir.is_dir()))
    }

    /// Removes the copy staged for `id`, one that did not read.
    pub fn unstage_klappe(&self, id: &str) -> Result<(), StoreError> {
        remove_dir(&self.klappe_path(id, Some(STAGED_EXT))?)
    }

    /// Removes the copy of `id` and whatever a fetch left of it.
    pub fn drop_klappe(&self, id: &str) -> Result<(), StoreError> {
        for ext in [None, Some(STAGED_EXT), Some(OLD_EXT)] {
            remove_dir(&self.klappe_path(id, ext)?)?;
        }
        Ok(())
    }

    fn klappe_path(&self, id: &str, ext: Option<&str>) -> Result<PathBuf, StoreError> {
        check_name(id)?;
        let name = match ext {
            Some(ext) => format!("{id}.{ext}"),
            None => id.to_string(),
        };
        Ok(self.data.join(KLAPPE_DIR).join(name))
    }
}

fn write_files(dir: &Path, files: &[(String, Vec<u8>)]) -> Result<(), StoreError> {
    fs::create_dir_all(dir).map_err(|source| io(dir, source))?;
    for (path, bytes) in files {
        let target = dir.join(relative(path)?);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|source| io(parent, source))?;
        }
        write_synced(&target, bytes)?;
    }
    Ok(())
}

/// `szenen/a.json` as a path below the copy; every part must be a plain name, so no `..`,
/// no absolute path and no hidden file.
fn relative(path: &str) -> Result<PathBuf, StoreError> {
    let mut out = PathBuf::new();
    for part in path.split('/') {
        check_name(part)?;
        out.push(part);
    }
    Ok(out)
}

/// Removes a folder with all it holds; one that is not there is no error.
fn remove_dir(dir: &Path) -> Result<(), StoreError> {
    match fs::remove_dir_all(dir) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(io(dir, e)),
        _ => Ok(()),
    }
}
