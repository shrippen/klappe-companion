//! How one project sets the module (owner, 15.12.2026): its analysis views and its checks before
//! the shoot. What was measured is the phone's, in `Book`.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::book::LightError;
use crate::look::Look;

/// The version of the document.
pub const SETTINGS_SCHEMA: u32 = 1;

/// The standard checks, by key; the catalogue names them.
pub const CHECKS: [&str; 7] = [
    "folds", "floor", "shadows", "kelvin", "separate", "shutter", "format",
];

/// One check of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    /// The key of a standard one, else a UUID.
    pub id: String,
    /// As the person named it; empty: the catalogue names it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// The list of a project that never changed its own.
pub fn standard_checks() -> Vec<Check> {
    CHECKS
        .map(|id| Check {
            id: id.to_string(),
            name: String::new(),
        })
        .to_vec()
}

/// Refuses a check that is not on the list.
pub(crate) fn known(checks: &[Check], id: &str) -> Result<(), LightError> {
    let found = checks.iter().any(|c| c.id == id);

    found
        .then_some(())
        .ok_or_else(|| LightError::NoCheck(id.to_string()))
}

/// The settings of one project; what it never set is the standard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub schema: u32,
    /// One that cannot be read is the default, so the checks stay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    look: Option<KeptLook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    checks: Option<Vec<Check>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: SETTINGS_SCHEMA,
            look: None,
            checks: None,
        }
    }
}

/// A look in the document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
struct KeptLook(#[serde(deserialize_with = "look_or_default")] Look);

/// A look as written, or the defaults for one this app cannot read or would refuse.
fn look_or_default<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<Look, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Written {
        Known(Look),
        Other(serde::de::IgnoredAny),
    }

    let look = match Written::deserialize(reader)? {
        Written::Known(look) => look,
        Written::Other(_) => return Ok(Look::default()),
    };

    Ok(if look.check().is_ok() {
        look
    } else {
        Look::default()
    })
}

impl Settings {
    /// The settings of the analysis views.
    pub fn look(&self) -> Look {
        self.look
            .as_ref()
            .map(|kept| kept.0.clone())
            .unwrap_or_default()
    }

    /// Keeps the settings of the analysis views.
    pub fn set_look(&mut self, look: Look) -> Result<(), LightError> {
        look.check()?;
        self.look = Some(KeptLook(look));

        Ok(())
    }

    pub fn checks(&self) -> Vec<Check> {
        self.checks.clone().unwrap_or_else(standard_checks)
    }

    /// Whether the project changed its checks.
    pub fn has_own_checks(&self) -> bool {
        self.checks.is_some()
    }

    /// Adds a check at the end.
    pub fn add_check(&mut self, name: &str) -> Result<(), LightError> {
        let name = named(name)?;
        self.own_checks().push(Check {
            id: Uuid::new_v4().to_string(),
            name,
        });

        Ok(())
    }

    pub fn rename_check(&mut self, id: &str, name: &str) -> Result<(), LightError> {
        let name = named(name)?;
        known(&self.checks(), id)?;
        for check in self.own_checks().iter_mut().filter(|c| c.id == id) {
            check.name.clone_from(&name);
        }

        Ok(())
    }

    /// Takes a check off the list; the walls kept still name it. Its tick stays in the setup, which
    /// is the same for every project.
    pub fn remove_check(&mut self, id: &str) -> Result<(), LightError> {
        known(&self.checks(), id)?;
        self.own_checks().retain(|c| c.id != id);

        Ok(())
    }

    /// The standard checks again.
    pub fn reset_checks(&mut self) {
        self.checks = None;
    }

    /// A project joined into this one leaves it what it has not set itself.
    pub fn joined(self, other: Self) -> Self {
        Self {
            schema: SETTINGS_SCHEMA,
            look: self.look.or(other.look),
            checks: self.checks.or(other.checks),
        }
    }

    /// The project's own list, begun with the standard one.
    fn own_checks(&mut self) -> &mut Vec<Check> {
        self.checks.get_or_insert_with(standard_checks)
    }
}

fn named(name: &str) -> Result<String, LightError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(LightError::NoName);
    }

    Ok(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Owner, 15.12.2026: each project may change the list.
    #[test]
    fn a_project_changes_its_checks() {
        let mut set = Settings::default();
        set.add_check(" Marker geklebt ").unwrap();
        set.rename_check("floor", "Boden hell").unwrap();
        set.remove_check("folds").unwrap();

        let names: Vec<_> = set.checks().iter().map(|c| c.name.clone()).collect();
        assert_eq!(
            (names[0].as_str(), names[6].as_str()),
            ("Boden hell", "Marker geklebt")
        );
        assert_eq!(set.add_check(" "), Err(LightError::NoName));
        assert_eq!(
            set.remove_check("x"),
            Err(LightError::NoCheck("x".to_string()))
        );

        set.reset_checks();
        assert_eq!(set.checks(), standard_checks());
    }

    #[test]
    fn a_joined_project_brings_what_the_other_lacks() {
        let wide = Look {
            frame_ratio: 1.85,
            ..Look::default()
        };
        let mut older = Settings::default();
        older.set_look(wide.clone()).unwrap();
        let mut younger = Settings::default();
        younger.set_look(Look::default()).unwrap();
        younger.add_check("Marker").unwrap();

        let both = older.joined(younger);
        assert_eq!(both.look(), wide, "its own stays");
        assert_eq!(both.checks().len(), 8);
    }

    // Reviews of #177: `view: ""` of an earlier build, and a number no later `set_look` took.
    #[test]
    fn a_look_that_cannot_be_used_keeps_the_checks() {
        for look in ["view: \"\"", "frame_ratio: 50"] {
            let text = format!("schema: 1\nlook:\n  {look}\nchecks:\n- id: floor\n");
            let set: Settings = serde_norway::from_str(&text).unwrap();
            assert_eq!(set.look(), Look::default(), "{look}");
            assert_eq!(set.checks().len(), 1);
        }
    }
}
