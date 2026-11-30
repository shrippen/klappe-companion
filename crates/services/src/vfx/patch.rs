//! The generic edit: merge a JSON object of fields into an entity.
//!
//! ```text
//! entity -> JSON -> merge {"scene": "12", "ring": {"kind": "band"}} -> entity
//! ```
//! Unknown names, wrong types and the fixed fields are refused, so a bad patch changes
//! nothing.

use companion_vfx::Stamp;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::error::ServiceError;

/// Set by the session or at creation, never by a page.
const FIXED: [&str; 6] = ["id", "created", "changed", "day_id", "run_id", "setup_id"];

const CHANGED: &str = "changed";

/// Structs inside an entity: their fields merge one by one (`{"scan": {"time": ..}}`
/// leaves the other scan fields). Any other value is replaced as a whole.
const NESTED: [&str; 4] = ["scan", "hdri", "after", "ring"];

/// `item` with `fields` merged in and `changed` set to `now`.
pub(super) fn apply<T: Serialize + DeserializeOwned>(
    item: &T,
    fields: &Value,
    now: Stamp,
) -> Result<T, ServiceError> {
    let patch = fields.as_object().ok_or(ServiceError::PatchNotObject)?;
    let mut base = serde_json::to_value(item)?;
    let Some(object) = base.as_object_mut() else {
        return Err(ServiceError::PatchNotObject);
    };

    merge(object, patch, "")?;
    // Settings have no `changed`.
    if object.contains_key(CHANGED) {
        object.insert(CHANGED.to_string(), Value::String(now.to_string()));
    }

    Ok(serde_json::from_value(base)?)
}

fn merge(
    base: &mut Map<String, Value>,
    patch: &Map<String, Value>,
    path: &str,
) -> Result<(), ServiceError> {
    for (key, new) in patch {
        let name = format!("{path}{key}");
        let Some(old) = base.get_mut(key) else {
            return Err(ServiceError::UnknownField(name));
        };
        if path.is_empty() && FIXED.contains(&key.as_str()) {
            return Err(ServiceError::FixedField(name));
        }

        let nested = NESTED.contains(&key.as_str());
        if let (true, Some(old), Some(new)) = (nested, old.as_object_mut(), new.as_object()) {
            merge(old, new, &format!("{name}."))?;
            continue;
        }

        *old = new.clone();
    }

    Ok(())
}
