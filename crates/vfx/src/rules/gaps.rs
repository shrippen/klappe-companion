//! Completeness (LF-50) and the list of open takes and splats (LF-51).

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::Sheet;
use crate::template::{Field, FieldId, Kind, Level, Values};
use crate::value::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapKind {
    /// A required field without value.
    Missing,
    /// A splat reminder not ticked.
    Unchecked,
    /// The slate exists twice in the day (LF-16). No field.
    DuplicateSlate,
}

impl GapKind {
    /// Text key of a gap without field.
    pub const DUPLICATE_SLATE: &'static str = "vfx.warn.duplicate_slate";
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub field: Option<FieldId>,
    pub kind: GapKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Day(Uuid),
    Take(Uuid),
    Splat(Uuid),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    pub target: Target,
    pub gaps: Vec<Gap>,
}

fn missing(fields: Vec<&Field>, values: &Values) -> Vec<Gap> {
    fields
        .into_iter()
        .filter(|f| f.required && !values.get(&f.id).is_some_and(Value::is_filled))
        .map(|f| Gap {
            field: Some(f.id.clone()),
            kind: GapKind::Missing,
        })
        .collect()
}

impl Sheet {
    /// What is missing on a take or splat, in template order.
    pub fn gaps(&self, target: Target) -> Result<Vec<Gap>, VfxError> {
        match target {
            Target::Day(id) => self.day_gaps(id),
            Target::Take(id) => self.take_gaps(id),
            Target::Splat(id) => self.splat_gaps(id),
        }
    }

    fn day_gaps(&self, id: Uuid) -> Result<Vec<Gap>, VfxError> {
        let values = &self.day(id)?.values;

        Ok(missing(self.template.visible(Level::Day, values), values))
    }

    fn take_gaps(&self, id: Uuid) -> Result<Vec<Gap>, VfxError> {
        let take = self.take(id)?;
        let empty = Values::new();
        let setup = self.answers_of(take).map_or(&empty, |s| &s.values);

        let mut out = missing(
            self.template.visible(Level::Take, &take.values),
            &take.values,
        );
        out.extend(missing(
            self.template.visible(Level::NewSetup, setup),
            setup,
        ));

        let twins = self
            .takes_of(take.day_id)
            .filter(|t| t.slate == take.slate)
            .count();
        if twins > 1 {
            out.push(Gap {
                field: None,
                kind: GapKind::DuplicateSlate,
            });
        }

        Ok(out)
    }

    /// Required fields without value, and every reminder check that is not true.
    fn splat_gaps(&self, id: Uuid) -> Result<Vec<Gap>, VfxError> {
        let values = &self.splat(id)?.values;
        let mut out = Vec::new();

        for field in self.template.visible(Level::Splat, values) {
            let kind = match (&field.kind, values.get(&field.id)) {
                (Kind::Check, Some(Value::Bool(true))) => continue,
                (Kind::Check, _) => GapKind::Unchecked,
                (_, Some(v)) if v.is_filled() => continue,
                _ if !field.required => continue,
                _ => GapKind::Missing,
            };
            out.push(Gap {
                field: Some(field.id.clone()),
                kind,
            });
        }

        Ok(out)
    }

    /// LF-51: the day itself, then its takes and splats that have gaps, in sheet order.
    pub fn open(&self, day_id: Uuid) -> Result<Vec<Open>, VfxError> {
        self.day(day_id)?;

        let day = std::iter::once(Target::Day(day_id));
        let takes = self.takes_of(day_id).map(|t| Target::Take(t.id));
        let splats = self.splats_of(day_id).map(|s| Target::Splat(s.id));
        let mut out = Vec::new();
        for target in day.chain(takes).chain(splats) {
            let gaps = self.gaps(target)?;
            if !gaps.is_empty() {
                out.push(Open { target, gaps });
            }
        }

        Ok(out)
    }
}
