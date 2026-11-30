//! Joining two devices' sheets (LF-61): a state-based join, so the result is the same on
//! both devices, whatever the order and however often it runs.
//!
//! ```text
//! merge(a, b)  =  per id: union          per value: the later mark wins (Reg::join)
//!                 gone: union, later mark   what `gone` lists is removed afterwards
//! ```
//! Neither side is changed and nothing is renumbered or rewritten: the join is commutative
//! (`merge(a, b) == merge(b, a)`), idempotent and associative, which is why an old backup
//! can be merged again without harm.

use std::collections::BTreeMap;

use uuid::Uuid;

use crate::model::{Day, Entity, Lens, SetupAnswers, Sheet, Splat, Take, SCHEMA};
use crate::template::{Field, FieldId, Template};

/// An entity that two copies of can be joined.
trait Join: Entity + Clone + serde::Serialize {
    /// The join of the changeable parts of two copies of one id; the unchangeable parts
    /// (parent, number, `born`) are `self`'s.
    fn join_with(&self, other: &Self) -> Self;
}

/// `a` is the copy the unchangeable parts are taken from: the earlier born, and on a tie
/// (not in valid data) the smaller JSON, so both devices still agree.
fn is_first<T: Join>(a: &T, b: &T) -> bool {
    let key = |e: &T| (e.born(), serde_json::to_string(e).unwrap_or_default());

    key(a) <= key(b)
}

impl Join for Day {
    fn join_with(&self, other: &Self) -> Self {
        Day {
            name: self.name.join(&other.name),
            date: self.date.join(&other.date),
            values: self.values.join(&other.values),
            ..self.clone()
        }
    }
}

impl Join for Take {
    fn join_with(&self, other: &Self) -> Self {
        Take {
            slate: self.slate.join(&other.slate),
            time: self.time.join(&other.time),
            values: self.values.join(&other.values),
            ..self.clone()
        }
    }
}

impl Join for SetupAnswers {
    fn join_with(&self, other: &Self) -> Self {
        SetupAnswers {
            values: self.values.join(&other.values),
            ..self.clone()
        }
    }
}

impl Join for Splat {
    fn join_with(&self, other: &Self) -> Self {
        Splat {
            room: self.room.join(&other.room),
            light: self.light.join(&other.light),
            time: self.time.join(&other.time),
            values: self.values.join(&other.values),
            ..self.clone()
        }
    }
}

impl Join for Lens {
    fn join_with(&self, other: &Self) -> Self {
        Lens {
            spec: self.spec.join(&other.spec),
            ..self.clone()
        }
    }
}

/// The union of two lists by id, in the order of `born`, then id.
fn join_list<T: Join>(a: &[T], b: &[T]) -> Vec<T> {
    let mut by_id: BTreeMap<Uuid, T> = a.iter().map(|e| (e.id(), e.clone())).collect();
    for other in b {
        let joined = match by_id.get(&other.id()) {
            Some(mine) if is_first(mine, other) => mine.join_with(other),
            Some(mine) => other.join_with(mine),
            None => other.clone(),
        };
        by_id.insert(other.id(), joined);
    }

    let mut out: Vec<T> = by_id.into_values().collect();
    out.sort_by_key(|e| (e.born(), e.id()));

    out
}

/// The union of two templates by field id; of a field both have, the later edit as a whole,
/// born at the earlier of the two.
fn join_template(a: &Template, b: &Template) -> Template {
    let mut by_id: BTreeMap<&FieldId, Field> =
        a.fields.iter().map(|f| (&f.id, f.clone())).collect();
    for other in &b.fields {
        let joined = match by_id.get(&other.id) {
            Some(mine) => join_field(mine, other),
            None => other.clone(),
        };
        by_id.insert(&other.id, joined);
    }

    let mut template = Template {
        fields: by_id.into_values().collect(),
    };
    template.normalize();

    template
}

fn join_field(a: &Field, b: &Field) -> Field {
    let key = |f: &Field| (f.at, serde_json::to_string(f).unwrap_or_default());
    let mut later = if key(a) >= key(b) {
        a.clone()
    } else {
        b.clone()
    };
    later.born = a.born.min(b.born);

    later
}

/// A user field's id as the id `gone` lists it by.
fn gone_id(field: &FieldId) -> Option<Uuid> {
    Uuid::parse_str(field.as_str()).ok()
}

/// The join of two sheets. Pure: neither is changed.
pub fn merge(a: &Sheet, b: &Sheet) -> Sheet {
    let mut gone = a.gone.clone();
    for (id, mark) in &b.gone {
        let later = gone.get(id).map_or(*mark, |mine| *mine.max(mark));
        gone.insert(*id, later);
    }

    let mut sheet = Sheet {
        schema: SCHEMA,
        project: a.project.join(&b.project),
        settings: a.settings.join(&b.settings),
        template: join_template(&a.template, &b.template),
        lenses: join_list(&a.lenses, &b.lenses),
        days: join_list(&a.days, &b.days),
        takes: join_list(&a.takes, &b.takes),
        splats: join_list(&a.splats, &b.splats),
        setups: join_list(&a.setups, &b.setups),
        gone,
    };
    sheet.drop_gone();

    sheet
}

impl Sheet {
    /// Removes what `gone` lists. Days and answers stay: a day is shown while something of
    /// it is left, see `live_days`.
    fn drop_gone(&mut self) {
        let gone = std::mem::take(&mut self.gone);
        let is_gone = |id: &Uuid| gone.contains_key(id);

        self.lenses.retain(|l| !is_gone(&l.id));
        self.takes.retain(|t| !is_gone(&t.id));
        self.splats.retain(|s| !is_gone(&s.id));
        self.template
            .fields
            .retain(|f| !gone_id(&f.id).is_some_and(|id| is_gone(&id)));
        let field_gone = |f: &FieldId| gone_id(f).is_some_and(|id| is_gone(&id));
        self.each_values(|values| values.retain_fields(|f| !field_gone(f)));

        self.gone = gone;
    }
}
