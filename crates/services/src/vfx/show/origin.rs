//! Where a take's values come from (QA Q4-12): what it is like, and which numbers it carried
//! over from the take before.

use std::collections::BTreeMap;

use klappe_datenblatt::{Mark, Reg, Take, Values};
use serde_json::Value;

use super::super::kinds::Group;
use super::super::views::FieldRow;
use crate::i18n::fill;
use crate::session::Session;

const LIKE_KEY: &str = "ui.take.like";
const LIKE_SLATE_KEY: &str = "ui.take.like_slate";

/// Every key this file names, for the catalogue tests.
#[cfg(test)]
pub(in crate::vfx) const KEYS: [&str; 2] = [LIKE_KEY, LIKE_SLATE_KEY];

/// The mark of each value. `Values` gives its marks only through its stored form.
fn marks(values: &Values) -> BTreeMap<String, Mark> {
    let Ok(json) = serde_json::to_value(values) else {
        return BTreeMap::new();
    };
    let Ok(regs) = serde_json::from_value::<BTreeMap<String, Reg<Value>>>(json) else {
        return BTreeMap::new();
    };

    regs.into_iter().map(|(id, reg)| (id, reg.at)).collect()
}

impl Session {
    /// "Wie Take 4"; "Wie 12/1 T4" when the take before is of another picture or setup, so
    /// that the number alone would mislead. Empty for the first take of a day.
    pub(super) fn like_text(&self, take: &Take, before: Option<&Take>) -> String {
        let Some(before) = before else {
            return String::new();
        };
        let (now, then) = (&take.slate.v, &before.slate.v);
        if now.picture != then.picture || now.setup != then.setup {
            return fill(
                self.text(LIKE_SLATE_KEY),
                &[&self.slate_text(&before.slate.v)],
            );
        }

        fill(self.text(LIKE_KEY), &[&before.slate.v.take.to_string()])
    }

    /// Marks the number rows of the first take of another picture whose value is still the one
    /// carried over (a new setup of the same picture often keeps them): it has the mark of the take's making; typing sets a later one.
    pub(super) fn mark_carried(&self, take: &Take, before: Option<&Take>, rows: &mut [FieldRow]) {
        if before.is_none_or(|b| b.slate.v.picture == take.slate.v.picture) {
            return;
        }

        let marks = marks(&take.values);
        let carried = |row: &FieldRow| {
            row.kind.group == Group::Numbers
                && row.value.is_some()
                && marks.get(&row.id) == Some(&take.born)
        };
        for row in rows {
            row.carried = carried(row);
            if let Some(pair) = row.pair.as_mut() {
                pair.carried = carried(pair);
            }
        }
    }
}
