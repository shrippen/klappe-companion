//! What a backup or a day's ZIP holds and what it lacks, as lines to show before it is shared.

use klappe_datenblatt::MediaKind;
use serde::Serialize;
use uuid::Uuid;

use super::media::file_name;
use crate::error::ServiceError;
use crate::i18n::fill;
use crate::session::Session;

const SEPARATOR: &str = ", ";
const NO_MEDIA_KEY: &str = "ui.without.media";
const NO_LIGHT_KEY: &str = "ui.without.light";
const LACKING_KEY: &str = "ui.without.lacking";

/// A countable thing.
#[derive(Debug, Clone, Copy)]
enum Thing {
    Project,
    Day,
    Take,
    Splat,
    Photo,
    Voice,
    Still,
}

impl Thing {
    const ALL: [Thing; 7] = [
        Thing::Project,
        Thing::Day,
        Thing::Take,
        Thing::Splat,
        Thing::Photo,
        Thing::Voice,
        Thing::Still,
    ];

    /// The texts of one and of several: "%1 Take", "%1 Takes".
    fn keys(self) -> [&'static str; 2] {
        match self {
            Thing::Project => ["ui.count.project.one", "ui.count.project.other"],
            Thing::Day => ["ui.count.day.one", "ui.count.day.other"],
            Thing::Take => ["ui.count.take.one", "ui.count.take.other"],
            Thing::Splat => ["ui.count.splat.one", "ui.count.splat.other"],
            Thing::Photo => ["ui.count.photo.one", "ui.count.photo.other"],
            Thing::Voice => ["ui.count.voice.one", "ui.count.voice.other"],
            Thing::Still => ["ui.count.still.one", "ui.count.still.other"],
        }
    }
}

/// Every key this file names, for the catalogue tests.
#[cfg(test)]
pub(crate) fn keys() -> Vec<&'static str> {
    let mut keys = vec![NO_MEDIA_KEY, NO_LIGHT_KEY, LACKING_KEY];
    keys.extend(Thing::ALL.iter().flat_map(|t| t.keys()));

    keys
}

/// What is in a file and what is not.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Contents {
    /// "2 Projekte, 1 Drehtag, 6 Takes".
    pub has: String,
    /// One line per kind of data left out: "Ohne Lichtmessungen".
    pub without: Vec<String>,
}

/// How many of each thing.
#[derive(Debug, Default)]
struct Counts {
    projects: usize,
    days: usize,
    takes: usize,
    splats: usize,
    photos: usize,
    voices: usize,
    stills: usize,
}

impl Counts {
    fn of(&self, thing: Thing) -> usize {
        match thing {
            Thing::Project => self.projects,
            Thing::Day => self.days,
            Thing::Take => self.takes,
            Thing::Splat => self.splats,
            Thing::Photo => self.photos,
            Thing::Voice => self.voices,
            Thing::Still => self.stills,
        }
    }
}

impl Session {
    /// What a backup holds: the projects as shown, with their days, takes, splats and the
    /// Sucher's stills. The media files and the light module's measurements are not in it.
    pub fn backup_contents(&self) -> Contents {
        let mut counts = Counts::default();
        for (project, sheet) in self.living() {
            counts.projects += 1;
            counts.stills += self.still_count(project.id);
            for day in sheet.live_days() {
                counts.days += 1;
                counts.takes += sheet.takes_of(day.id).count();
                counts.splats += sheet.splats_of(day.id).count();
            }
        }

        Contents {
            has: self.count_line(&counts),
            without: vec![
                self.text(NO_MEDIA_KEY).to_string(),
                self.text(NO_LIGHT_KEY).to_string(),
            ],
        }
    }

    /// What the day's ZIP holds: its takes and splats and their photos and voice notes, as far as
    /// this device has the files. The light module's measurements are not in it.
    pub(crate) fn day_contents(&self, day: Uuid) -> Result<Contents, ServiceError> {
        let sheet = self.sheet();
        sheet.day(day)?;

        let mut counts = Counts::default();
        let mut lacking = 0_usize;
        let owners = sheet
            .takes_of(day)
            .map(|t| t.id)
            .chain(sheet.splats_of(day).map(|s| s.id));
        for owner in owners {
            for medium in sheet.media_of(owner) {
                if self.store().media_path(&file_name(medium))?.is_none() {
                    lacking += 1;
                    continue;
                }
                match medium.kind {
                    MediaKind::Photo => counts.photos += 1,
                    MediaKind::Voice => counts.voices += 1,
                }
            }
        }
        counts.takes = sheet.takes_of(day).count();
        counts.splats = sheet.splats_of(day).count();

        let mut without = vec![self.text(NO_LIGHT_KEY).to_string()];
        if lacking > 0 {
            without.push(fill(self.text(LACKING_KEY), &[&lacking.to_string()]));
        }

        Ok(Contents {
            has: self.count_line(&counts),
            without,
        })
    }

    /// "2 Projekte, 1 Drehtag": the things with a count above 0, each in singular or plural.
    fn count_line(&self, counts: &Counts) -> String {
        let parts: Vec<String> = Thing::ALL
            .into_iter()
            .filter(|t| counts.of(*t) > 0)
            .map(|t| {
                let n = counts.of(t);
                fill(self.text(t.keys()[usize::from(n != 1)]), &[&n.to_string()])
            })
            .collect();

        parts.join(SEPARATOR)
    }
}
