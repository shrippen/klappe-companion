//! The texts of names the pages get from the session, so no page builds a catalogue key
//! (`"ui.unit." + unit`): the kind of a trash entry or an open item, a focus unit, a level. The `match`es have no fallback: a new kind does not build before it has a key.

use klappe_datenblatt::{Level, TrashKind, Unit};

use super::show::stored_name;
#[cfg(test)]
use super::show::SHOTS_KEYS;
use super::views::OptionView;
use crate::session::Session;

pub(super) const OPEN_DAY_KEY: &str = "ui.kind.day";
pub(super) const OPEN_TAKE_KEY: &str = "ui.kind.take";
pub(super) const OPEN_SPLAT_KEY: &str = "ui.kind.splat";

#[cfg(test)]
const TRASH_KINDS: [TrashKind; 7] = [
    TrashKind::Project,
    TrashKind::Day,
    TrashKind::Take,
    TrashKind::Splat,
    TrashKind::Lens,
    TrashKind::Filter,
    TrashKind::Field,
];
#[cfg(test)]
const UNITS: [Unit; 2] = [Unit::M, Unit::Ft];

fn trash_kind_key(kind: TrashKind) -> &'static str {
    match kind {
        TrashKind::Project => "ui.trash.kind.project",
        TrashKind::Day => "ui.trash.kind.day",
        TrashKind::Take => "ui.trash.kind.take",
        TrashKind::Splat => "ui.trash.kind.splat",
        TrashKind::Lens => "ui.trash.kind.lens",
        TrashKind::Filter => "ui.trash.kind.filter",
        TrashKind::Field => "ui.trash.kind.field",
    }
}

fn unit_key(unit: Unit) -> &'static str {
    match unit {
        Unit::M => "ui.unit.m",
        Unit::Ft => "ui.unit.ft",
    }
}

/// Every key this file names, for the catalogue tests (a page may use some of them too).
#[cfg(test)]
pub(crate) fn named_keys() -> Vec<&'static str> {
    let mut keys = vec![
        OPEN_DAY_KEY,
        OPEN_TAKE_KEY,
        OPEN_SPLAT_KEY,
        super::close::CLOSED_KEY,
        super::close::CHANGED_KEY,
        super::close::UNSHARED_KEY,
    ];
    keys.extend(SHOTS_KEYS);
    keys.extend(TRASH_KINDS.map(trash_kind_key));
    keys.extend(UNITS.map(unit_key));
    keys.extend(super::contents::keys());
    keys.extend(super::show::ORIGIN_KEYS);

    keys
}

impl Session {
    /// The text of what a trash entry is: "Take", "Objektiv".
    pub fn trash_kind_text(&self, kind: TrashKind) -> String {
        self.text(trash_kind_key(kind)).to_string()
    }

    pub(super) fn unit_text(&self, unit: Unit) -> String {
        self.text(unit_key(unit)).to_string()
    }

    /// The levels of the template in order, each by its name and text.
    pub(super) fn level_options(&self) -> Vec<OptionView> {
        Level::ALL
            .into_iter()
            .map(|level| OptionView {
                value: stored_name(level),
                text: self.text(level.key()).to_string(),
            })
            .collect()
    }
}
