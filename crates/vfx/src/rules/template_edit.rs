//! Edits of the field template (LF-40, LF-43). Each edit is checked on a copy first, so a
//! refused one changes nothing.

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::Sheet;
use crate::stamp::Stamp;
use crate::template::{Field, FieldId, Kind, Label, Level, Template};

/// Parts of `take.yaml` the app writes itself; no field may use these paths.
const TAKE_RESERVED: [&str; 6] = [
    "schema",
    "klappe",
    "drehtag",
    "uhrzeit",
    "hero.datei",
    "witness.datei",
];
const DAY_RESERVED: [&str; 2] = ["schema", "drehtag"];
const SPLAT_RESERVED: [&str; 6] = ["schema", "splat", "drehtag", "raum", "licht", "uhrzeit"];
/// What a lens field writes below its key.
pub(crate) const LENS_KEYS: [&str; 4] = ["name", "brennweite_mm", "anamorph", "squeeze"];
/// Gap between orders, so a field can be put in between by hand.
const ORDER_STEP: u32 = 10;
/// Length of the generated export key's id part.
const KEY_ID_LEN: usize = 8;

/// Changes to a field; `None` leaves a part as it is.
#[derive(Debug, Clone, Default)]
pub struct FieldEdit {
    /// The user's own name; the field stops using its catalogue key.
    pub label: Option<String>,
    /// Only user fields.
    pub kind: Option<Kind>,
    pub enabled: Option<bool>,
    pub required: Option<bool>,
    pub carry: Option<bool>,
    pub condition: Option<Option<FieldId>>,
    pub export_key: Option<String>,
    pub order: Option<u32>,
}

fn path(key: &str) -> Vec<String> {
    key.split('.').map(str::to_string).collect()
}

/// Every leaf path a file group writes: (the key it came from, its path).
fn leaves(fields: &[&Field], reserved: &[&str]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<_> = reserved.iter().map(|k| (k.to_string(), path(k))).collect();
    for field in fields.iter().filter(|f| f.enabled) {
        if field.kind != Kind::Lens {
            out.push((field.export_key.clone(), path(&field.export_key)));
            continue;
        }
        for part in LENS_KEYS {
            let mut p = path(&field.export_key);
            p.push(part.to_string());
            out.push((field.export_key.clone(), p));
        }
    }

    out
}

/// Empty segments and clashes (equal paths, or one a prefix of the other).
fn check_group(fields: &[&Field], reserved: &[&str]) -> Result<(), VfxError> {
    let leaves = leaves(fields, reserved);
    for (n, (key, a)) in leaves.iter().enumerate() {
        if a.iter().any(|s| s.trim().is_empty()) {
            return Err(VfxError::BadKey(key.clone()));
        }
        for (other, b) in &leaves[n + 1..] {
            if a.starts_with(b) || b.starts_with(a) {
                return Err(VfxError::BadKey(other.clone()));
            }
        }
    }

    Ok(())
}

impl Template {
    /// Export keys and conditions are consistent.
    pub(crate) fn check(&self) -> Result<(), VfxError> {
        let take: Vec<&Field> = self
            .fields
            .iter()
            .filter(|f| matches!(f.level, Level::Take | Level::NewSetup))
            .collect();
        let splat: Vec<&Field> = self
            .fields
            .iter()
            .filter(|f| f.level == Level::Splat)
            .collect();
        check_group(&take, &TAKE_RESERVED)?;
        check_group(&splat, &SPLAT_RESERVED)?;
        let day: Vec<&Field> = self
            .fields
            .iter()
            .filter(|f| f.level == Level::Day)
            .collect();
        check_group(&day, &DAY_RESERVED)?;

        for field in &self.fields {
            let Some(condition) = &field.condition else {
                continue;
            };
            let target = self.field(condition);
            let fits = target.is_some_and(|c| c.level == field.level && c.kind == Kind::Check);
            if !fits || condition == &field.id {
                return Err(VfxError::BadCondition(field.id.0.clone()));
            }
        }

        Ok(())
    }
}

impl Sheet {
    /// A new user field at the end of its level; the export key is a placeholder until
    /// the page sets one.
    pub fn add_field(
        &mut self,
        level: Level,
        label: &str,
        kind: Kind,
        now: Stamp,
    ) -> Result<FieldId, VfxError> {
        let id = Uuid::new_v4().to_string();
        let top = self.template.of_level(level).last().map_or(0, |f| f.order);
        let short: String = id.chars().take(KEY_ID_LEN).collect();
        let field = Field {
            id: FieldId(id),
            level,
            label: Label::Text(label.to_string()),
            kind,
            order: top + ORDER_STEP,
            enabled: true,
            carry: level == Level::Take,
            required: false,
            condition: None,
            export_key: format!("feld_{short}"),
        };
        let id = field.id.clone();

        let mut next = self.template.clone();
        next.fields.push(field);
        self.commit(next, now)?;

        Ok(id)
    }

    pub fn edit_field(
        &mut self,
        id: &FieldId,
        edit: FieldEdit,
        now: Stamp,
    ) -> Result<(), VfxError> {
        let mut next = self.template.clone();
        let field = next
            .fields
            .iter_mut()
            .find(|f| &f.id == id)
            .ok_or_else(|| VfxError::UnknownField(id.0.clone()))?;

        if edit.kind.is_some() && !id.is_user() {
            return Err(VfxError::StandardField(id.0.clone()));
        }
        let new_kind = edit.kind.filter(|k| k != &field.kind);
        if let Some(label) = edit.label {
            field.label = Label::Text(label);
        }
        if let Some(kind) = &new_kind {
            field.kind = kind.clone();
        }
        field.enabled = edit.enabled.unwrap_or(field.enabled);
        field.required = edit.required.unwrap_or(field.required);
        field.carry = edit.carry.unwrap_or(field.carry);
        field.order = edit.order.unwrap_or(field.order);
        if let Some(condition) = edit.condition {
            field.condition = condition;
        }
        if let Some(key) = edit.export_key {
            field.export_key = key;
        }

        self.commit(next, now)?;
        if new_kind.is_some() {
            self.clear_values(|f, _| f == id);
        }

        Ok(())
    }

    /// Removes a user field with its values; a standard field can only be switched off.
    pub fn remove_field(&mut self, id: &FieldId, now: Stamp) -> Result<(), VfxError> {
        if !id.is_user() {
            return Err(VfxError::StandardField(id.0.clone()));
        }

        let mut next = self.template.clone();
        next.fields.retain(|f| &f.id != id);
        for field in &mut next.fields {
            if field.condition.as_ref() == Some(id) {
                field.condition = None;
            }
        }
        self.commit(next, now)?;
        self.clear_values(|f, _| f == id);

        Ok(())
    }

    fn commit(&mut self, mut next: Template, now: Stamp) -> Result<(), VfxError> {
        next.check()?;
        next.changed = Some(now);
        self.template = next;

        Ok(())
    }
}
