//! The trash (LF-63): what is deleted stays 14 days with its data; after that `purge` removes
//! the data on this device, the entry stays with its deletion mark, so its id stays taken.

use jiff::civil::date;
use jiff::tz::Offset;
use jiff::Timestamp;

use crate::mark::Reg;
use crate::model::{Entity, LensSpec, Optics, Sheet, Slate};
use crate::stamp::Stamp;
use crate::template::Values;

/// How long a deleted entry keeps its data.
pub const TRASH_DAYS: i64 = 14;
const SECS_PER_DAY: i64 = 86_400;

fn expired(entry: &impl Entity, cutoff: i64) -> bool {
    entry.deleted().is_some_and(|mark| mark.secs() < cutoff)
}

impl Sheet {
    /// Removes the data of the entries deleted more than `TRASH_DAYS` before `now_secs`
    /// (Unix seconds): values, names, slates and times. The entries stay with their deletion
    /// mark and empty registers older than any edit, so a copy another device restored
    /// brings its data back in a merge, and one that still holds the old data does not undo
    /// the deletion. Gives the number of entries emptied.
    pub fn purge(&mut self, now_secs: i64) -> usize {
        let cutoff = now_secs - TRASH_DAYS * SECS_PER_DAY;
        let epoch = Stamp::new(Timestamp::UNIX_EPOCH, Offset::UTC);
        let mut emptied = 0;

        for take in self.takes.iter_mut().filter(|t| expired(*t, cutoff)) {
            let blank = Slate {
                picture: String::new(),
                setup: String::new(),
                take: 0,
            };
            take.slate = Reg::zero(blank);
            take.time = Reg::zero(epoch);
            take.values = Values::new();
            emptied += 1;
        }
        for splat in self.splats.iter_mut().filter(|s| expired(*s, cutoff)) {
            splat.room = Reg::zero(String::new());
            splat.light = Reg::zero(String::new());
            splat.time = Reg::zero(None);
            splat.values = Values::new();
            emptied += 1;
        }
        for lens in self.lenses.iter_mut().filter(|l| expired(*l, cutoff)) {
            let blank = LensSpec {
                name: String::new(),
                focal_mm: None,
                optics: Optics::Spherical,
                squeeze: None,
            };
            lens.spec = Reg::zero(blank);
            emptied += 1;
        }
        for day in self.days.iter_mut().filter(|d| expired(*d, cutoff)) {
            day.name = Reg::zero(String::new());
            day.date = Reg::zero(date(1970, 1, 1));
            day.values = Values::new();
            emptied += 1;
        }

        let gone: Vec<_> = self
            .template
            .fields
            .iter()
            .filter(|f| f.deleted.v.is_some_and(|mark| mark.secs() < cutoff))
            .map(|f| f.id.clone())
            .collect();
        emptied += gone.len();
        self.each_values(|values| values.retain_fields(|f| !gone.contains(f)));

        emptied
    }
}
