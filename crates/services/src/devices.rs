//! The names of the devices: this device's own, chosen on the settings page, and the others'
//! as the sync read them from `unterwegs/geraete/<device>.yaml` (Klappe's FORMAT.md, "Daten
//! vom Set"). Both are the installation's own like the device id: never in a backup.
//!
//! ```text
//! settings page ─▶ geraet.yaml ─▶ sync ─▶ unterwegs/geraete/<this device>.yaml
//! unterwegs/geraete/<other>.yaml ─▶ sync ─▶ geraete.yaml ─▶ "Zuletzt: VFX-Assistenz · 11:42"
//! ```

use std::collections::BTreeMap;

use companion_remote::Fetched;
use klappe_datenblatt::{device_file, DeviceId};
use serde::{Deserialize, Serialize};

use crate::error::ServiceError;
use crate::klappe::KlappeLink;
use crate::session::Session;

/// Name of the document that holds this device's name.
const OWN_DOC: &str = "geraet";
/// Name of the document that holds the names read from the other devices.
const KNOWN_DOC: &str = "geraete";
const FOLDER: &str = "unterwegs/geraete";
const FILE_EXT: &str = ".yaml";
/// The schema of a device's name file; a newer one is left alone.
const SCHEMA: u32 = 1;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Own {
    name: String,
}

/// The names read from the other devices, by device id as text.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Known {
    names: BTreeMap<String, String>,
}

/// The content of a device's file in `unterwegs/geraete/`.
#[derive(Debug, Serialize, Deserialize)]
struct NameFile {
    schema: u32,
    #[serde(default)]
    name: String,
}

/// Whether a path below `unterwegs/geraete/` is no device file: only `*.yaml` right there
/// count.
pub(crate) fn skipped(path: &str) -> bool {
    path.contains('/') || !path.ends_with(FILE_EXT)
}

pub(crate) fn folder(link: &KlappeLink) -> String {
    format!("{}/{FOLDER}", link.folder)
}

impl Session {
    /// The name the person gave this device; empty for none.
    pub fn device_name(&self) -> String {
        let own: Option<Own> = self.store().load(OWN_DOC).unwrap_or_else(|e| {
            eprintln!("geraet.yaml unreadable: {e}");
            None
        });

        own.unwrap_or_default().name
    }

    /// Saves the name of this device; it goes to the others with the next sync.
    pub fn set_device_name(&self, name: &str) -> Result<(), ServiceError> {
        let own = Own {
            name: name.trim().to_string(),
        };
        self.store().save(OWN_DOC, &own)?;

        Ok(())
    }

    /// This device's file for `unterwegs/geraete/`.
    pub(crate) fn name_bytes(&self) -> Result<Vec<u8>, ServiceError> {
        let file = NameFile {
            schema: SCHEMA,
            name: self.device_name(),
        };

        Ok(serde_norway::to_string(&file)?.into_bytes())
    }

    /// Keeps the names of the files read. A file that is bad, of a newer schema or this
    /// device's own is left out; the sync goes on and the names read before stay.
    pub(crate) fn take_names(&self, files: Vec<Fetched>) {
        let mut known = self.known_names();
        let before = known.names.clone();

        let own = device_file(self.device());
        for file in files {
            // This device's own file is no news; it is not logged as left alone.
            if file.path == own {
                continue;
            }
            let Some((id, name)) = self.read_name(&file) else {
                eprintln!("device name file {} left alone", file.path);
                continue;
            };
            known.names.insert(id, name);
        }
        if known.names == before {
            return;
        }

        if let Err(e) = self.store().save(KNOWN_DOC, &known) {
            eprintln!("device names not kept: {e}");
        }
    }

    /// The device id and name in a file; `None` when it is bad or of a newer schema.
    fn read_name(&self, file: &Fetched) -> Option<(String, String)> {
        let stem = file.path.strip_suffix(FILE_EXT)?;
        let id: DeviceId = stem.parse().ok()?;

        let text = std::str::from_utf8(&file.bytes).ok()?;
        let parsed: NameFile = serde_norway::from_str(text).ok()?;
        if parsed.schema != SCHEMA {
            return None;
        }

        Some((id.to_string(), parsed.name.trim().to_string()))
    }

    /// The name of another device; empty when none is known.
    pub(crate) fn name_of(&self, device: DeviceId) -> String {
        let mut known = self.known_names();

        known.names.remove(&device.to_string()).unwrap_or_default()
    }

    fn known_names(&self) -> Known {
        self.store()
            .load(KNOWN_DOC)
            .unwrap_or_else(|e| {
                eprintln!("geraete.yaml unreadable, starting over: {e}");
                None
            })
            .unwrap_or_default()
    }
}
