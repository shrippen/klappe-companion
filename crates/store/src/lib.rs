//! The only block that touches the app's files (ARCHITECTURE.md).
//!
//! ```text
//! <data>/<name>.yaml      documents, written atomically: <name>.yaml.tmp, fsync, rename
//! <data>/auto/<file>      the app's own safety copies, a flat folder, never shared
//! <data>/beiseite/<file>  documents that could not be read, before they are written anew
//! <data>/medien/<id>.<ext> photos and voice notes, never in a backup or safety copy
//! <outbox>/<file>         finished exports and files picked for import
//! <data>/klappe/<id>/     the copy of a linked Klappe project as last fetched (klappe.rs)
//! ```
//! Names are flat (`kopf-<id>`, `licht`); a name with a path separator is refused, so no
//! caller can leave the two folders.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;

mod klappe;

const DOC_EXT: &str = "yaml";
const TMP_EXT: &str = "yaml.tmp";
const AUTO_DIR: &str = "auto";
const ASIDE_DIR: &str = "beiseite";
const MEDIA_DIR: &str = "medien";
const MEDIA_TMP_EXT: &str = "tmp";
const AUTO_TMP: &str = "half.tmp";

/// What can go wrong reading or writing the app's files.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("invalid name {0:?}")]
    Name(String),
    #[error("file {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("document {path}: {source}")]
    Yaml {
        path: PathBuf,
        source: serde_norway::Error,
    },
}

/// The data folder and the outbox, given at start by the platform.
#[derive(Debug, Clone)]
pub struct Store {
    data: PathBuf,
    outbox: PathBuf,
}

impl Store {
    /// Opens both folders, creating them if missing.
    pub fn open(data: &Path, outbox: &Path) -> Result<Self, StoreError> {
        for dir in [data, outbox] {
            fs::create_dir_all(dir).map_err(|source| io(dir, source))?;
        }
        Ok(Self {
            data: data.to_path_buf(),
            outbox: outbox.to_path_buf(),
        })
    }

    /// Reads document `name`; `None` if it was never written.
    pub fn load<T: DeserializeOwned>(&self, name: &str) -> Result<Option<T>, StoreError> {
        let path = self.doc_path(name)?;
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(io(&path, source)),
        };

        serde_norway::from_str(&text)
            .map(Some)
            .map_err(|source| StoreError::Yaml { path, source })
    }

    /// Writes document `name` so that a crash leaves the old or the new file, never half.
    pub fn save<T: Serialize>(&self, name: &str, doc: &T) -> Result<(), StoreError> {
        let path = self.doc_path(name)?;
        let text = serde_norway::to_string(doc).map_err(|source| StoreError::Yaml {
            path: path.clone(),
            source,
        })?;

        let tmp = self.data.join(format!("{name}.{TMP_EXT}"));
        write_synced(&tmp, text.as_bytes())?;
        fs::rename(&tmp, &path).map_err(|source| io(&path, source))?;

        // The rename itself is durable only once the folder is synced.
        File::open(&self.data)
            .and_then(|dir| dir.sync_all())
            .map_err(|source| io(&self.data, source))
    }

    /// Removes document `name` and what a broken-off `save` left of it; one that is not there is no
    /// error.
    pub fn remove(&self, name: &str) -> Result<(), StoreError> {
        let path = self.doc_path(name)?;
        remove_if_there(&self.data.join(format!("{name}.{TMP_EXT}")))?;
        remove_if_there(&path)
    }

    /// The names of the documents whose name starts with `prefix`, sorted; a half-written
    /// `.yaml.tmp` is not one.
    pub fn names(&self, prefix: &str) -> Result<Vec<String>, StoreError> {
        let entries = fs::read_dir(&self.data).map_err(|source| io(&self.data, source))?;
        let mut names = Vec::new();
        for entry in entries {
            let path = entry.map_err(|source| io(&self.data, source))?.path();
            let is_doc = path.extension().is_some_and(|ext| ext == DOC_EXT);
            let name = path.file_stem().and_then(|stem| stem.to_str());
            if let Some(name) = name.filter(|n| is_doc && n.starts_with(prefix)) {
                names.push(name.to_string());
            }
        }
        names.sort();

        Ok(names)
    }

    /// Writes a finished file into the outbox and returns its path for the platform. It never
    /// replaces a file: a name in use gets `-2`, `-3`, ... before its extension (`a.json`,
    /// `a-2.json`).
    pub fn put_outbox_new(&self, file: &str, bytes: &[u8]) -> Result<PathBuf, StoreError> {
        check_name(file)?;
        let (stem, ext) = file.rsplit_once('.').unwrap_or((file, ""));

        let mut n = 1;
        loop {
            let name = match (n, ext) {
                (1, _) => file.to_string(),
                (_, "") => format!("{stem}-{n}"),
                _ => format!("{stem}-{n}.{ext}"),
            };
            let path = self.outbox.join(name);
            match File::create_new(&path) {
                Ok(mut f) => {
                    f.write_all(bytes)
                        .and_then(|()| f.sync_all())
                        .map_err(|source| io(&path, source))?;
                    return Ok(path);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(source) => return Err(io(&path, source)),
            }
        }
    }

    /// Writes a safety copy into `<data>/auto/`; the folder is made on first use.
    pub fn put_auto(&self, file: &str, bytes: &[u8]) -> Result<(), StoreError> {
        check_name(file)?;
        let dir = self.data.join(AUTO_DIR);
        fs::create_dir_all(&dir).map_err(|source| io(&dir, source))?;

        // A copy written anew is whole, the old or the new one. One name for all: at most one half
        // copy is ever left behind.
        let tmp = dir.join(AUTO_TMP);
        write_synced(&tmp, bytes)?;
        let to = dir.join(file);
        fs::rename(&tmp, &to).map_err(|source| io(&to, source))
    }

    /// Copies document `name` unchanged to `<data>/beiseite/<name>-1.yaml`, or the next number
    /// without a copy yet. The copy is synced before this returns. Apart from `auto/`, as a
    /// document that stays on this phone has a copy that stays too.
    pub fn set_aside(&self, name: &str) -> Result<(), StoreError> {
        let path = self.doc_path(name)?;
        let bytes = fs::read(&path).map_err(|source| io(&path, source))?;
        let dir = self.data.join(ASIDE_DIR);
        fs::create_dir_all(&dir).map_err(|source| io(&dir, source))?;

        let mut number = 1;
        let free = loop {
            let file = dir.join(format!("{name}-{number}.{DOC_EXT}"));
            if !file.exists() {
                break file;
            }
            number += 1;
        };

        write_synced(&free, &bytes)
    }

    /// Copies document `name` unchanged into `<data>/auto/` as `file`, so a later write of
    /// the document loses nothing. The copy is synced before this returns.
    pub fn copy_to_auto(&self, name: &str, file: &str) -> Result<(), StoreError> {
        let path = self.doc_path(name)?;
        let bytes = fs::read(&path).map_err(|source| io(&path, source))?;

        self.put_auto(file, &bytes)
    }

    /// The names of the safety copies, sorted; none if there never was one.
    pub fn auto_names(&self) -> Result<Vec<String>, StoreError> {
        let dir = self.data.join(AUTO_DIR);
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => return Err(io(&dir, source)),
        };

        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|source| io(&dir, source))?;
            if let Ok(name) = entry.file_name().into_string() {
                names.push(name);
            }
        }
        names.sort();

        Ok(names)
    }

    /// Reads a safety copy.
    pub fn read_auto(&self, file: &str) -> Result<Vec<u8>, StoreError> {
        check_name(file)?;
        let path = self.data.join(AUTO_DIR).join(file);

        fs::read(&path).map_err(|source| io(&path, source))
    }

    /// Removes what a broken-off `put_auto` left.
    pub fn drop_half_auto(&self) -> Result<(), StoreError> {
        self.remove_auto(AUTO_TMP)
    }

    /// Removes a safety copy; one that is not there is no error.
    pub fn remove_auto(&self, file: &str) -> Result<(), StoreError> {
        check_name(file)?;
        let path = self.data.join(AUTO_DIR).join(file);
        remove_if_there(&path)
    }

    /// Reads a file the platform copied into the outbox (an import).
    pub fn read_outbox(&self, file: &str) -> Result<Vec<u8>, StoreError> {
        check_name(file)?;
        let path = self.outbox.join(file);
        fs::read(&path).map_err(|source| io(&path, source))
    }

    /// Replaces a file of the outbox by `bytes`: written beside it and renamed, so a failure
    /// leaves the old file whole.
    pub fn replace_outbox(&self, file: &str, bytes: &[u8]) -> Result<(), StoreError> {
        check_name(file)?;
        let path = self.outbox.join(file);
        let tmp = self.outbox.join(format!("{file}.{MEDIA_TMP_EXT}"));

        write_synced(&tmp, bytes)?;
        fs::rename(&tmp, &path).map_err(|source| io(&path, source))
    }

    /// Copies the outbox file into `<data>/medien/<name>` (synced, atomic) and leaves it in
    /// the outbox, so a failure later on loses nothing.
    pub fn keep_media(&self, outbox_file: &str, name: &str) -> Result<(), StoreError> {
        check_name(outbox_file)?;
        check_name(name)?;
        let from = self.outbox.join(outbox_file);
        let bytes = fs::read(&from).map_err(|source| io(&from, source))?;

        self.put_media(name, &bytes)
    }

    /// Writes media file `name` from bytes (a download), synced and atomic: a crash leaves no
    /// half file.
    pub fn put_media(&self, name: &str, bytes: &[u8]) -> Result<(), StoreError> {
        check_name(name)?;
        let dir = self.data.join(MEDIA_DIR);
        fs::create_dir_all(&dir).map_err(|source| io(&dir, source))?;
        let tmp = dir.join(format!("{name}.{MEDIA_TMP_EXT}"));
        write_synced(&tmp, bytes)?;
        let to = dir.join(name);
        fs::rename(&tmp, &to).map_err(|source| io(&to, source))?;

        File::open(&dir)
            .and_then(|d| d.sync_all())
            .map_err(|source| io(&dir, source))
    }

    /// Removes a file from the outbox; one that is not there is no error.
    pub fn drop_outbox(&self, file: &str) -> Result<(), StoreError> {
        check_name(file)?;
        let path = self.outbox.join(file);
        remove_if_there(&path)
    }

    /// Removes every file of the outbox. Only at start: what lies there then was handed on, or
    /// belongs to a page that is gone.
    pub fn clear_outbox(&self) -> Result<(), StoreError> {
        let entries = fs::read_dir(&self.outbox).map_err(|source| io(&self.outbox, source))?;
        for entry in entries {
            let path = entry.map_err(|source| io(&self.outbox, source))?.path();
            if path.is_file() {
                remove_if_there(&path)?;
            }
        }

        Ok(())
    }

    /// Removes media file `name` and what a broken-off `put_media` left of it; one that is not
    /// there is no error.
    pub fn forget_media(&self, name: &str) -> Result<(), StoreError> {
        check_name(name)?;
        let dir = self.data.join(MEDIA_DIR);
        remove_if_there(&dir.join(format!("{name}.{MEDIA_TMP_EXT}")))?;
        remove_if_there(&dir.join(name))
    }

    /// The size of a file in the outbox.
    pub fn outbox_len(&self, file: &str) -> Result<u64, StoreError> {
        check_name(file)?;
        let path = self.outbox.join(file);

        fs::metadata(&path)
            .map(|m| m.len())
            .map_err(|source| io(&path, source))
    }

    /// The bytes of media file `name`; `None` if the device has no such file.
    pub fn read_media(&self, name: &str) -> Result<Option<Vec<u8>>, StoreError> {
        check_name(name)?;
        let path = self.data.join(MEDIA_DIR).join(name);
        match fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(io(&path, source)),
        }
    }

    /// The path of media file `name` if it exists, for the platform to open.
    pub fn media_path(&self, name: &str) -> Result<Option<PathBuf>, StoreError> {
        check_name(name)?;
        let path = self.data.join(MEDIA_DIR).join(name);

        Ok(path.is_file().then_some(path))
    }

    fn doc_path(&self, name: &str) -> Result<PathBuf, StoreError> {
        check_name(name)?;
        Ok(self.data.join(format!("{name}.{DOC_EXT}")))
    }
}

fn check_name(name: &str) -> Result<(), StoreError> {
    let bad = name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']);
    if bad {
        return Err(StoreError::Name(name.to_owned()));
    }
    Ok(())
}

/// Removes the file at `path`; one that is not there is no error.
fn remove_if_there(path: &Path) -> Result<(), StoreError> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(path, e)),
        _ => Ok(()),
    }
}

fn write_synced(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let mut file = File::create(path).map_err(|source| io(path, source))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|source| io(path, source))
}

fn io(path: &Path, source: std::io::Error) -> StoreError {
    StoreError::Io {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests;
