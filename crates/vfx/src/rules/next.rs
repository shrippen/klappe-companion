//! Taking values over: next take (LF-11), new setup (LF-20), what changed (LF-12).

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{SetupAnswers, Sheet, Slate, Take};
use crate::stamp::Stamp;
use crate::template::{FieldId, Level, Values};

impl Sheet {
    /// The previous take (LF-11, LF-12, LF-20): the take of the same day created right
    /// before this one (by `created`, ties by position in the list), whatever its setup;
    /// `None` for the first.
    pub fn previous_take(&self, id: Uuid) -> Result<Option<&Take>, VfxError> {
        let take = self.take(id)?;
        let key = |at: usize, t: &Take| (t.created, at);
        let mine = key(
            self.takes.iter().position(|t| t.id == id).unwrap_or(0),
            take,
        );

        Ok(self
            .takes
            .iter()
            .enumerate()
            .filter(|(at, t)| t.day_id == take.day_id && key(*at, t) < mine)
            .max_by_key(|(at, t)| key(*at, t))
            .map(|(_, t)| t))
    }

    /// The take of the day created last: where carried values come from.
    fn last_of_day(&self, day_id: Uuid) -> Option<&Take> {
        self.takes
            .iter()
            .enumerate()
            .filter(|(_, t)| t.day_id == day_id)
            .max_by_key(|(at, t)| (t.created, *at))
            .map(|(_, t)| t)
    }

    /// Takes sharing day, picture and setup with `take` (itself included).
    fn group_of<'a>(&'a self, take: &'a Take) -> impl Iterator<Item = &'a Take> {
        self.takes_of(take.day_id).filter(move |t| {
            t.slate.picture == take.slate.picture && t.slate.setup == take.slate.setup
        })
    }

    /// The answers record of day + picture + setup; created when missing.
    pub(crate) fn ensure_setup(
        &mut self,
        day_id: Uuid,
        picture: &str,
        setup: &str,
        now: Stamp,
    ) -> Uuid {
        let known = self
            .setups
            .iter()
            .find(|s| s.day_id == day_id && s.picture == picture && s.setup == setup);
        if let Some(known) = known {
            return known.id;
        }

        let record = SetupAnswers {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            day_id,
            picture: picture.to_string(),
            setup: setup.to_string(),
            values: Values::new(),
        };
        let id = record.id;
        self.setups.push(record);

        id
    }

    fn push_take(&mut self, day_id: Uuid, slate: Slate, values: Values, now: Stamp) -> Uuid {
        self.ensure_setup(day_id, &slate.picture, &slate.setup, now);
        let take = Take {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            day_id,
            slate,
            time: now,
            values,
        };
        let id = take.id;
        self.takes.push(take);

        id
    }

    /// A blank take with the given slate. A slate used before is allowed (LF-16).
    pub fn add_take(&mut self, day_id: Uuid, slate: Slate, now: Stamp) -> Result<Uuid, VfxError> {
        self.day(day_id)?;

        Ok(self.push_take(day_id, slate, Values::new(), now))
    }

    pub fn set_slate(&mut self, id: Uuid, slate: Slate, now: Stamp) -> Result<(), VfxError> {
        let day_id = self.take(id)?.day_id;
        self.ensure_setup(day_id, &slate.picture, &slate.setup, now);

        let take = self.take_mut(id)?;
        take.slate = slate;
        take.changed = now;

        Ok(())
    }

    /// The values of enabled take fields that are marked "carry".
    fn carried(&self, values: &Values) -> Values {
        let mut out = Values::new();
        for field in self.template.of_level(Level::Take) {
            let Some(value) = values.get(&field.id) else {
                continue;
            };
            if field.enabled && field.carry {
                out.insert(field.id.clone(), value.clone());
            }
        }

        out
    }

    /// Carried values of the day's last take.
    fn carried_into(&self, day_id: Uuid) -> Values {
        self.last_of_day(day_id)
            .map_or_else(Values::new, |t| self.carried(&t.values))
    }

    /// LF-11: take + 1 (the highest of the setup, plus one), carried values copied from
    /// the day's last take.
    pub fn next_take(&mut self, id: Uuid, now: Stamp) -> Result<Uuid, VfxError> {
        let take = self.take(id)?;
        let top = self.group_of(take).map(|t| t.slate.take).max();
        let slate = Slate {
            take: top.unwrap_or(take.slate.take) + 1,
            ..take.slate.clone()
        };
        let day_id = take.day_id;
        let values = self.carried_into(day_id);

        Ok(self.push_take(day_id, slate, values, now))
    }

    /// The setup number to offer: the take's plus one when numeric ("4" gives "5"),
    /// else empty.
    pub fn propose_setup(&self, id: Uuid) -> Result<String, VfxError> {
        let setup = &self.take(id)?.slate.setup;

        Ok(setup
            .trim()
            .parse::<u32>()
            .map(|n| (n + 1).to_string())
            .unwrap_or_default())
    }

    /// LF-20: take 1 of `setup` in the same picture, carried values copied from the day's
    /// last take, answers record created.
    pub fn new_setup(&mut self, id: Uuid, setup: &str, now: Stamp) -> Result<Uuid, VfxError> {
        let take = self.take(id)?;
        let slate = Slate {
            picture: take.slate.picture.clone(),
            setup: setup.to_string(),
            take: 1,
        };
        let day_id = take.day_id;
        let values = self.carried_into(day_id);

        Ok(self.push_take(day_id, slate, values, now))
    }

    /// LF-12: enabled take fields whose value differs from the previous take's.
    pub fn changed_fields(&self, id: Uuid) -> Result<Vec<FieldId>, VfxError> {
        let take = self.take(id)?;
        let Some(before) = self.previous_take(id)? else {
            return Ok(Vec::new());
        };

        Ok(self
            .template
            .of_level(Level::Take)
            .into_iter()
            .filter(|f| f.enabled && take.values.get(&f.id) != before.values.get(&f.id))
            .map(|f| f.id.clone())
            .collect())
    }
}
