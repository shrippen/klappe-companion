//! Making new entities from existing ones: next take, duplicates, lens pre-fill.

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{AfterShoot, Hdri, Scan, Setup, Sheet, Take};
use crate::stamp::Stamp;

/// Longest file extension that is split off before counting.
const MAX_EXT: usize = 4;

impl Sheet {
    /// LF-03: take n+1 with the previous take's values, except clip names (counted up where
    /// a pattern is seen), check marks and note. Returns the new take's id.
    pub fn next_take(&mut self, prev_id: Uuid, now: Stamp) -> Result<Uuid, VfxError> {
        let prev = self.take(prev_id)?.clone();
        let last = self
            .takes_of(prev.setup_id)
            .map(|t| t.number)
            .max()
            .unwrap_or(prev.number)
            .max(prev.number);

        let mut take = Take::new(prev.setup_id, last + 1, now);
        take.hero_clip = prev.hero_clip.as_deref().and_then(count_up);
        take.osmo_clip = prev.osmo_clip.as_deref().and_then(count_up);
        take.pattern_from_s = prev.pattern_from_s;
        take.pattern_to_s = prev.pattern_to_s;
        take.offset_s = prev.offset_s;
        take.vfx = prev.vfx;
        take.focus_start = prev.focus_start;
        take.focus_end = prev.focus_end;

        let id = take.id;
        self.takes.push(take);

        Ok(id)
    }

    /// A new setup in the run: the scene of the run's last setup, the next free number.
    pub fn new_setup(&mut self, run_id: Uuid, now: Stamp) -> Result<Uuid, VfxError> {
        self.run(run_id)?;
        let scene = self
            .setups_of(run_id)
            .last()
            .map(|s| s.scene.clone())
            .unwrap_or_default();

        let mut setup = Setup::new(run_id, &scene, "", now);
        setup.number = self.next_number(&setup);

        let id = setup.id;
        self.setups.push(setup);

        Ok(id)
    }

    /// A blank take after the setup's highest number (1 for the first).
    pub fn add_take(&mut self, setup_id: Uuid, now: Stamp) -> Result<Uuid, VfxError> {
        self.setup(setup_id)?;
        let last = self.takes_of(setup_id).map(|t| t.number).max().unwrap_or(0);

        let take = Take::new(setup_id, last + 1, now);
        let id = take.id;
        self.takes.push(take);

        Ok(id)
    }

    /// LF-04: same rig, next free number in the same run and scene. No takes are copied.
    pub fn duplicate_setup(&mut self, setup_id: Uuid, now: Stamp) -> Result<Uuid, VfxError> {
        let mut setup = self.setup(setup_id)?.clone();
        setup.number = self.next_number(&setup);
        setup.id = Uuid::new_v4();
        setup.created = now;
        setup.changed = now;

        let id = setup.id;
        self.setups.push(setup);

        Ok(id)
    }

    /// LF-04: same room and day, new id, checklists cleared. Setups are not copied.
    /// The folder name stays; the user renames it (simplest reading).
    pub fn duplicate_run(&mut self, run_id: Uuid, now: Stamp) -> Result<Uuid, VfxError> {
        let mut run = self.run(run_id)?.clone();
        run.id = Uuid::new_v4();
        run.created = now;
        run.changed = now;
        run.scan = Scan::default();
        run.hdri = Hdri::default();
        run.after = AfterShoot::default();

        let id = run.id;
        self.runs.push(run);

        Ok(id)
    }

    /// LF-35: choosing a lens fills focal length, optics, squeeze and focus ring data.
    /// All five are overwritten, also with "empty", so the setup matches the lens.
    pub fn apply_lens(
        &mut self,
        setup_id: Uuid,
        lens_id: Uuid,
        now: Stamp,
    ) -> Result<(), VfxError> {
        let lens = self.lens(lens_id)?.clone();
        let setup = self.setup_mut(setup_id)?;
        setup.lens_id = Some(lens.id);
        setup.focal_mm = lens.focal_mm;
        setup.optics = lens.optics;
        setup.squeeze = lens.squeeze;
        setup.ring = lens.ring;
        setup.changed = now;

        Ok(())
    }

    /// Highest numeric setup number of the same run and scene, plus one ("1" if none).
    fn next_number(&self, like: &Setup) -> String {
        let highest = self
            .setups_of(like.run_id)
            .filter(|s| s.scene == like.scene)
            .filter_map(|s| s.number.parse::<u32>().ok())
            .max()
            .unwrap_or(0);

        (highest + 1).to_string()
    }
}

/// Counts up the last digit group of a clip name, keeping its width:
/// `DSC_6529.MP4` -> `DSC_6530.MP4`, `CAM_20261203221500_0001_D` -> `..._0002_D`.
/// `None` without digits or when the group would grow (`9999`).
pub fn count_up(name: &str) -> Option<String> {
    let (stem, ext) = split_ext(name);
    let end = stem.rfind(|c: char| c.is_ascii_digit())? + 1;
    let start = stem[..end]
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .len();
    let digits = &stem[start..end];

    let next = digits.parse::<u64>().ok()?.checked_add(1)?;
    let counted = format!("{next:0width$}", width = digits.len());
    if counted.len() > digits.len() {
        return None;
    }

    Some(format!("{}{counted}{}{ext}", &stem[..start], &stem[end..]))
}

/// Splits `.MP4` off: a short alphanumeric tail with a letter, so `MP4` is not a counter.
fn split_ext(name: &str) -> (&str, &str) {
    let Some(dot) = name.rfind('.') else {
        return (name, "");
    };
    let tail = &name[dot + 1..];
    let is_ext = !tail.is_empty()
        && tail.len() <= MAX_EXT
        && tail.chars().all(|c| c.is_ascii_alphanumeric())
        && tail.chars().any(|c| c.is_ascii_alphabetic());
    if !is_ext {
        return (name, "");
    }

    name.split_at(dot)
}

#[cfg(test)]
mod tests {
    use super::count_up;

    #[test]
    fn counts_the_last_group_and_keeps_width() {
        assert_eq!(count_up("DSC_6529").as_deref(), Some("DSC_6530"));
        assert_eq!(count_up("DSC_6529.MP4").as_deref(), Some("DSC_6530.MP4"));
        assert_eq!(
            count_up("CAM_20261203221500_0001_D").as_deref(),
            Some("CAM_20261203221500_0002_D")
        );
        assert_eq!(
            count_up("CAM_20261203221500_0009_D.OSV").as_deref(),
            Some("CAM_20261203221500_0010_D.OSV")
        );
        assert_eq!(count_up("A0099").as_deref(), Some("A0100"));
    }

    #[test]
    fn no_pattern_or_no_room_gives_none() {
        assert_eq!(count_up("Hero"), None);
        assert_eq!(count_up("Hero.MP4"), None);
        assert_eq!(count_up(""), None);
        assert_eq!(count_up("DSC_9999"), None);
    }
}
