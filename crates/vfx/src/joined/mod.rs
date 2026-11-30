//! Joining (LF-05): two projects, or two days of a project, that are one in fact. Joining
//! copies nothing: the younger entry gets the register `belongs` pointing at the older, and
//! from then on the app reads both as one.
//!
//! ```text
//! stored                         read as one (read_as_one)            edit (write_back)
//! P1 ─ days, takes ...           P1' = P1 + P2, one template,         the change goes back to
//! P2 ─ belongs → P1              one lens list, days joined           the stored entries:
//!      days, takes ...                                                 new things into P1
//! ```
//! `belongs` points only at an entry that is older (by `born`, then id), so a chain ends at
//! the oldest entry and there is no cycle, whatever two devices join. Everything above the
//! rules (the session, the pages, the exports) sees only the read-as-one data.

mod back;
mod fold;

use std::collections::BTreeMap;

use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Mark, Now, Reg};
use crate::model::{Day, Entity, Sheet};
use crate::projects::same_name;

pub use back::write_back;
pub use fold::read_as_one;

/// An entry that can belong to an older one of its kind.
trait Part: Entity {
    fn belongs(&self) -> Option<Uuid>;
}

impl Part for Sheet {
    fn belongs(&self) -> Option<Uuid> {
        self.belongs.v
    }
}

impl Part for Day {
    fn belongs(&self) -> Option<Uuid> {
        self.belongs.v
    }
}

/// How old an entry is: the order of joining and of the chain's end.
fn age<T: Entity>(entry: &T) -> (Mark, Uuid) {
    (entry.born(), entry.id())
}

/// The oldest entry each one leads to: follows `belongs` while it points at an entry that is
/// there and older. A pointer at a younger or missing entry is ignored, so this ends, and a
/// cycle in damaged data cannot loop.
fn roots<T: Part>(items: &[T]) -> BTreeMap<Uuid, Uuid> {
    let by_id: BTreeMap<Uuid, &T> = items.iter().map(|e| (e.id(), e)).collect();

    items
        .iter()
        .map(|start| {
            let mut now = start;
            while let Some(next) = now.belongs().and_then(|id| by_id.get(&id)) {
                if age(*next) >= age(now) {
                    break;
                }
                now = next;
            }

            (start.id(), now.id())
        })
        .collect()
}

/// Pairs (older, younger) of entries of the same name: each later one with the oldest of
/// its name. `items` is in the order of age.
fn same_name_pairs<'a, T: Entity + 'a>(
    items: impl Iterator<Item = &'a T>,
    name: impl Fn(&T) -> &str,
) -> Vec<(Uuid, Uuid)> {
    let mut firsts: Vec<&T> = Vec::new();
    let mut pairs = Vec::new();
    for item in items {
        match firsts.iter().find(|f| same_name(name(f), name(item))) {
            Some(first) => pairs.push((first.id(), item.id())),
            None => firsts.push(item),
        }
    }

    pairs
}

/// The two ids as (older, younger).
fn by_age<T: Entity>(a: &T, b: &T) -> (Uuid, Uuid) {
    if age(a) <= age(b) {
        return (a.id(), b.id());
    }

    (b.id(), a.id())
}

/// The shown projects of the read-as-one list that share a name: pairs (older, younger).
pub fn project_offers(view: &[Sheet]) -> Vec<(Uuid, Uuid)> {
    let mut shown: Vec<&Sheet> = view.iter().filter(|s| s.shown()).collect();
    shown.sort_by_key(|s| age(*s));

    same_name_pairs(shown.into_iter(), |s| s.project.v.as_str())
}

/// Joins the projects `a` and `b` (or the projects they already belong to): the younger gets
/// the mark. Nothing else is changed.
pub fn join_projects(sheets: &mut [Sheet], a: Uuid, b: Uuid, now: Now) -> Result<(), VfxError> {
    let roots = roots(sheets);
    let root = |id: Uuid| {
        let found = roots.get(&id).copied();
        found.ok_or(VfxError::NotFound {
            kind: "project",
            id,
        })
    };
    let (ra, rb) = (root(a)?, root(b)?);
    if ra == rb {
        return Err(VfxError::NotJoinable);
    }

    let find = |id: Uuid| {
        let found = sheets.iter().find(|s| s.id == id);
        found.ok_or(VfxError::NotFound {
            kind: "project",
            id,
        })
    };
    let (older, younger) = by_age(find(ra)?, find(rb)?);
    for sheet in sheets.iter_mut().filter(|s| s.id == younger) {
        sheet.belongs = Reg::new(Some(older), now.mark);
    }

    Ok(())
}

impl Sheet {
    /// Pairs (older, younger) of shown days of the same name (LF-05).
    pub fn day_offers(&self) -> Vec<(Uuid, Uuid)> {
        same_name_pairs(self.live_days().into_iter(), |d| d.name.v.as_str())
    }

    /// Joins the days `a` and `b`: the younger gets the mark. Both must be shown days of
    /// this project as it is read (one that already belongs to another is not).
    pub fn join_days(&mut self, a: Uuid, b: Uuid, now: Now) -> Result<(), VfxError> {
        if a == b {
            return Err(VfxError::NotJoinable);
        }

        let (older, younger) = by_age(self.day(a)?, self.day(b)?);
        self.day_mut(younger)?.belongs = Reg::new(Some(older), now.mark);

        Ok(())
    }

    /// Names of the lenses that are two although they share a name (their focal length or
    /// optics differ): reported after joining (LF-05).
    pub fn same_name_lenses(&self) -> Vec<String> {
        let lenses = self.live_lenses();
        let pairs = same_name_pairs(lenses.iter().copied(), |l| l.spec.v.name.as_str());
        let name = |id: Uuid| {
            lenses
                .iter()
                .find(|l| l.id == id)
                .map(|l| l.spec.v.name.clone())
        };

        let mut out: Vec<String> = pairs.iter().filter_map(|(first, _)| name(*first)).collect();
        out.dedup();

        out
    }
}
