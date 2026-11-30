//! The trash (LF-63): what is deleted and can come back, restoring, and the final removal
//! of the data after the keeping time.
//!
//! ```text
//! delete   deleted = Some(mark)         hidden, nothing removed
//! restore  deleted = None, new mark     an edit like any other, the later wins in a merge
//! purge    old deletions: data blanked  id and deleted mark stay; blank registers carry the
//!                                       oldest mark, so a copy with data from another device
//!                                       wins in a merge
//! ```
//! A child deleted with its parent (same mark) is no entry of its own: it comes with the
//! parent. A child restored out of a deleted parent brings the parent back alone, without
//! its other children: the parent is its container.

use jiff::civil::Date;
use jiff::tz::Offset;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Mark, Now, Reg};
use crate::model::{Entity, LensSpec, Optics, Settings, Sheet, Slate};
use crate::stamp::Stamp;
use crate::template::{Field, Label, Values};

const SECS_PER_DAY: i64 = 24 * 60 * 60;
const KEEP_DAYS: i64 = 14;
/// How long a deleted entry stays recoverable (LF-63).
pub const TRASH_KEEP_SECS: i64 = KEEP_DAYS * SECS_PER_DAY;

/// What a trash entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrashKind {
    Project,
    Day,
    Take,
    Splat,
    Lens,
    Filter,
    Field,
}

/// One deleted entry that can still come back.
#[derive(Debug, Clone, PartialEq)]
pub struct TrashEntry {
    pub kind: TrashKind,
    /// The id: a UUID, or the field's id.
    pub key: String,
    /// Its name: the day's, `12/4 T1` for a take, `S3` for a splat.
    pub label: String,
    /// The day a take or splat belongs to.
    pub day: Option<String>,
    pub deleted: Mark,
}

fn entry(kind: TrashKind, key: String, label: String, deleted: Mark) -> TrashEntry {
    TrashEntry {
        kind,
        key,
        label,
        day: None,
        deleted,
    }
}

fn parse_id(key: &str) -> Result<Uuid, VfxError> {
    Uuid::parse_str(key).map_err(|_| VfxError::BadId(key.to_string()))
}

fn gone(kind: &'static str, id: Uuid) -> VfxError {
    VfxError::NotFound { kind, id }
}

fn back(now: Now) -> Reg<Option<Mark>> {
    Reg::new(None, now.mark)
}

/// The mark of a deletion at `since_secs` or later, unless it is the parent's own: that
/// entry comes back with the parent.
fn listed(deleted: Option<Mark>, parent: Option<Mark>, since_secs: i64) -> Option<Mark> {
    let mark = deleted?;

    (mark.secs() >= since_secs && parent != Some(mark)).then_some(mark)
}

/// Deleted before `before_secs`.
fn old(deleted: Option<Mark>, before_secs: i64) -> bool {
    deleted.is_some_and(|m| m.secs() < before_secs)
}

fn take_label(slate: &Slate) -> String {
    format!("{}/{} T{}", slate.picture, slate.setup, slate.take)
}

fn field_name(field: &Field) -> String {
    match &field.label {
        Label::Key(text) | Label::Text(text) => text.clone(),
    }
}

impl Sheet {
    /// The deleted entries that came after `since_secs` and can be restored.
    pub fn trash(&self, since_secs: i64) -> Vec<TrashEntry> {
        let mut out = Vec::new();
        if !self.shown() {
            if let Some(mark) = listed(self.deleted.v, None, since_secs) {
                let key = self.id.to_string();
                out.push(entry(TrashKind::Project, key, self.project.v.clone(), mark));
            }
        }
        self.trash_days(since_secs, &mut out);
        self.trash_in_days(since_secs, &mut out);
        self.trash_config(since_secs, &mut out);

        out
    }

    fn trash_days(&self, since_secs: i64, out: &mut Vec<TrashEntry>) {
        let shown: Vec<Uuid> = self.live_days().iter().map(|d| d.id).collect();
        for day in self.days.iter().filter(|d| !shown.contains(&d.id)) {
            if let Some(mark) = listed(day.deleted.v, self.deleted.v, since_secs) {
                let key = day.id.to_string();
                out.push(entry(TrashKind::Day, key, day.name.v.clone(), mark));
            }
        }
    }

    fn trash_in_days(&self, since_secs: i64, out: &mut Vec<TrashEntry>) {
        let day_of = |id: Uuid| self.days.iter().find(|d| d.id == id);
        let items = self
            .takes
            .iter()
            .map(|t| {
                (
                    TrashKind::Take,
                    t.id,
                    t.day_id,
                    t.deleted.v,
                    take_label(&t.slate.v),
                )
            })
            .chain(
                self.splats
                    .iter()
                    .map(|s| (TrashKind::Splat, s.id, s.day_id, s.deleted.v, s.label())),
            );
        for (kind, id, day_id, deleted, label) in items {
            let parent = day_of(day_id);
            let Some(mark) = listed(deleted, parent.and_then(|d| d.deleted.v), since_secs) else {
                continue;
            };
            let mut item = entry(kind, id.to_string(), label, mark);
            item.day = parent.map(|d| d.name.v.clone());
            out.push(item);
        }
    }

    fn trash_config(&self, since_secs: i64, out: &mut Vec<TrashEntry>) {
        let lenses = self.lenses.iter().map(|l| {
            (
                TrashKind::Lens,
                l.id.to_string(),
                l.deleted.v,
                l.spec.v.name.clone(),
            )
        });
        let filters = self.filters.iter().map(|f| {
            (
                TrashKind::Filter,
                f.id.to_string(),
                f.deleted.v,
                f.spec.v.name.clone(),
            )
        });
        let fields = self
            .template
            .fields
            .iter()
            .map(|f| (TrashKind::Field, f.id.0.clone(), f.deleted.v, field_name(f)));
        for (kind, key, deleted, label) in lenses.chain(filters).chain(fields) {
            if let Some(mark) = listed(deleted, None, since_secs) {
                out.push(entry(kind, key, label, mark));
            }
        }
    }

    /// Takes a deleted entry back: an edit with the mark of `now`. A take or splat out of a
    /// deleted day brings the day back, a day out of a deleted project the project, each
    /// alone; a day or project brings back what was deleted along with it. Values were never
    /// touched, so a lens or field is back with all of them.
    pub fn restore(&mut self, kind: TrashKind, key: &str, now: Now) -> Result<(), VfxError> {
        match kind {
            TrashKind::Project => self.restore_project(now),
            TrashKind::Day => self.restore_day(parse_id(key)?, now),
            TrashKind::Take | TrashKind::Splat => self.restore_in_day(kind, parse_id(key)?, now),
            TrashKind::Lens => self.restore_lens(parse_id(key)?, now),
            TrashKind::Filter => self.restore_filter(parse_id(key)?, now),
            TrashKind::Field => self.restore_field(key, now),
        }
    }

    fn restore_lens(&mut self, id: Uuid, now: Now) -> Result<(), VfxError> {
        let lens = self
            .lenses
            .iter_mut()
            .find(|l| l.id == id && l.is_deleted());
        lens.ok_or(gone("lens", id))?.deleted = back(now);

        Ok(())
    }

    fn restore_filter(&mut self, id: Uuid, now: Now) -> Result<(), VfxError> {
        let filter = self
            .filters
            .iter_mut()
            .find(|f| f.id == id && f.is_deleted());
        filter.ok_or(gone("filter", id))?.deleted = back(now);

        Ok(())
    }

    fn restore_field(&mut self, key: &str, now: Now) -> Result<(), VfxError> {
        let mut fields = self.template.fields.iter_mut();
        let field = fields.find(|f| f.id.0 == key && f.deleted.v.is_some());
        field
            .ok_or(VfxError::UnknownField(key.to_string()))?
            .deleted = back(now);

        Ok(())
    }

    fn restore_project(&mut self, now: Now) -> Result<(), VfxError> {
        let mark = self.deleted.v.ok_or(gone("project", self.id))?;
        self.deleted = back(now);

        let days: Vec<Uuid> = self
            .days
            .iter()
            .filter(|d| d.deleted.v == Some(mark))
            .map(|d| d.id)
            .collect();
        for day in days {
            self.restore_day(day, now)?;
        }

        Ok(())
    }

    /// The day with what was deleted along with it, and its project if that is deleted.
    fn restore_day(&mut self, id: Uuid, now: Now) -> Result<(), VfxError> {
        let day = self.days.iter_mut().find(|d| d.id == id && d.is_deleted());
        let day = day.ok_or(gone("day", id))?;
        let mark = day.deleted.v;
        day.deleted = back(now);
        self.revive_project(now);

        for take in self.takes.iter_mut().filter(|t| t.deleted.v == mark) {
            take.deleted = back(now);
        }
        for splat in self.splats.iter_mut().filter(|s| s.deleted.v == mark) {
            splat.deleted = back(now);
        }

        Ok(())
    }

    /// A take or splat; its day and project come back alone if they are deleted.
    fn restore_in_day(&mut self, kind: TrashKind, id: Uuid, now: Now) -> Result<(), VfxError> {
        let (name, day) = match kind {
            TrashKind::Take => (
                "take",
                self.takes
                    .iter()
                    .find(|t| t.id == id && t.is_deleted())
                    .map(|t| t.day_id),
            ),
            _ => (
                "splat",
                self.splats
                    .iter()
                    .find(|s| s.id == id && s.is_deleted())
                    .map(|s| s.day_id),
            ),
        };
        let day = day.ok_or(gone(name, id))?;

        self.revive_project(now);
        let day = self.days.iter_mut().find(|d| d.id == day && d.is_deleted());
        if let Some(day) = day {
            day.deleted = back(now);
        }
        self.takes
            .iter_mut()
            .filter(|t| t.id == id)
            .for_each(|t| t.deleted = back(now));
        self.splats
            .iter_mut()
            .filter(|s| s.id == id)
            .for_each(|s| s.deleted = back(now));

        Ok(())
    }

    /// The project is back alone if it is deleted.
    fn revive_project(&mut self, now: Now) {
        if self.is_deleted() {
            self.deleted = back(now);
        }
    }

    /// Removes the data of what was deleted before `before_secs`, on this device only: the
    /// entry keeps its id and its deletion; its data become blank registers with the oldest
    /// mark, so a copy that another device restored later brings its data back in a merge.
    /// A day or project that is still shown, kept by entries nobody here deleted, stays.
    pub fn purge(&mut self, before_secs: i64) {
        self.purge_entries(before_secs);
        self.purge_config(before_secs);

        let gone = !self.shown() && old(self.deleted.v, before_secs);
        if gone {
            self.purge_project();
        }
    }

    fn purge_entries(&mut self, before_secs: i64) {
        let shown: Vec<Uuid> = self.live_days().iter().map(|d| d.id).collect();
        let epoch = Stamp::new(Timestamp::UNIX_EPOCH, Offset::UTC);

        for take in self
            .takes
            .iter_mut()
            .filter(|t| old(t.deleted.v, before_secs))
        {
            take.slate = Reg::zero(Slate {
                picture: String::new(),
                setup: String::new(),
                take: 0,
            });
            take.time = Reg::zero(epoch);
            take.values = Values::new();
        }
        for splat in self
            .splats
            .iter_mut()
            .filter(|s| old(s.deleted.v, before_secs))
        {
            splat.room = Reg::zero(String::new());
            splat.light = Reg::zero(String::new());
            splat.time = Reg::zero(None);
            splat.values = Values::new();
        }

        let days = self.days.iter_mut();
        for day in days.filter(|d| old(d.deleted.v, before_secs) && !shown.contains(&d.id)) {
            day.name = Reg::zero(String::new());
            day.date = Reg::zero(Date::constant(1970, 1, 1));
            day.values = Values::new();
            self.setups
                .iter_mut()
                .filter(|s| s.day_id == day.id)
                .for_each(|s| s.values = Values::new());
        }
    }

    fn purge_config(&mut self, before_secs: i64) {
        self.lenses
            .iter_mut()
            .filter(|l| old(l.deleted.v, before_secs))
            .for_each(|l| l.spec = blank_lens());
        self.filters
            .iter_mut()
            .filter(|f| old(f.deleted.v, before_secs))
            .for_each(|f| f.spec = Reg::zero(blank_filter()));

        let dead: Vec<_> = self
            .template
            .fields
            .iter_mut()
            .filter(|f| old(f.deleted.v, before_secs))
            .map(|field| {
                blank_field(field);
                field.id.clone()
            })
            .collect();
        for id in &dead {
            self.drop_field_values(id);
        }
    }

    fn drop_field_values(&mut self, id: &crate::template::FieldId) {
        let lists = [
            self.days
                .iter_mut()
                .map(|d| &mut d.values)
                .collect::<Vec<_>>(),
            self.takes.iter_mut().map(|t| &mut t.values).collect(),
            self.splats.iter_mut().map(|s| &mut s.values).collect(),
            self.setups.iter_mut().map(|s| &mut s.values).collect(),
        ];
        for values in lists.into_iter().flatten() {
            values.drop_field(id);
        }
    }

    /// A deleted project that is gone for good: its name, settings and lists of lenses,
    /// filters and own fields are blank.
    fn purge_project(&mut self) {
        self.project = Reg::zero(String::new());
        self.settings = Reg::zero(Settings::default());
        self.lenses.iter_mut().for_each(|l| l.spec = blank_lens());
        self.filters
            .iter_mut()
            .for_each(|f| f.spec = Reg::zero(blank_filter()));
        for field in self.template.fields.iter_mut().filter(|f| f.id.is_user()) {
            blank_field(field);
        }
    }
}

fn blank_lens() -> Reg<LensSpec> {
    Reg::zero(LensSpec {
        name: String::new(),
        focal_mm: None,
        optics: Optics::Spherical,
        squeeze: None,
    })
}

fn blank_filter() -> crate::model::FilterSpec {
    crate::model::FilterSpec {
        name: String::new(),
        strengths: Vec::new(),
    }
}

fn blank_field(field: &mut Field) {
    field.label = Label::Text(String::new());
    field.export_key = String::new();
    field.suggestions = Vec::new();
    field.condition = None;
    field.at = Mark::ZERO;
}
