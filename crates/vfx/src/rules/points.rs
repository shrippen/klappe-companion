//! Checklist points: one list feeds progress (LF-60), the gaps for export (LF-61) and the
//! open list of a day (LF-62).
//!
//! A point is a check mark or a field worth filling. What counts, per section:
//!
//! - Scan (run): the 5 checks of LF-20. The extra fields (time, clip names) do not count.
//! - HDRI (run): the 2 checks, plus position, exposure times, first file, last file, time.
//! - Rig (setup): lens, focal length, optics (a custom squeeze needs its factor), hero
//!   profile, movement; tripod height only when the movement is a tripod.
//! - Witness (setup): Osmo profile, Osmo lens, the 2 checks.
//! - Focus ring (setup): kind, carrier, diameter, stroke, "in Klecks"; the full sweep only
//!   for an engraving.
//! - Takes (per take): hero clip, Osmo clip, pattern near, clap audible. "Useful" is a
//!   verdict, not a to-do, so it does not count.
//! - After shoot (run): the 3 checks of LF-50.
//!
//! Required for export (LF-61): lens, focal length, optics, hero profile, Osmo profile,
//! tripod height if tripod, hero and Osmo clip of every take.

use uuid::Uuid;

use crate::choices::{Bewegung, FokusringArt, Optik, Section};
use crate::error::VfxError;
use crate::model::{AfterShoot, Hdri, Run, Scan, Setup, Sheet, Take};

/// Which kind of entity a point or gap belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Day,
    Run,
    Setup,
    Take,
}

/// An entity to jump to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub kind: Kind,
    pub id: Uuid,
}

/// One item of a checklist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Point {
    pub target: Target,
    pub section: Section,
    pub key: &'static str,
    pub done: bool,
    pub required: bool,
}

/// A point still open: where it is and which text names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub target: Target,
    pub key: &'static str,
}

/// "4/6" of a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub done: u32,
    pub total: u32,
}

impl Progress {
    /// A section without points is not complete.
    pub fn is_complete(&self) -> bool {
        self.total > 0 && self.done == self.total
    }
}

/// Counts the points of one section.
pub fn progress(points: &[Point], section: Section) -> Progress {
    let mut counted = Progress { done: 0, total: 0 };
    for point in points.iter().filter(|p| p.section == section) {
        counted.total += 1;
        counted.done += u32::from(point.done);
    }

    counted
}

/// Required points still open (LF-61).
pub fn gaps(points: &[Point]) -> Vec<Gap> {
    collect(points, |p| p.required)
}

/// Every point still open (LF-62).
pub fn open(points: &[Point]) -> Vec<Gap> {
    collect(points, |_| true)
}

fn collect(points: &[Point], keep: impl Fn(&Point) -> bool) -> Vec<Gap> {
    points
        .iter()
        .filter(|p| !p.done && keep(p))
        .map(|p| Gap {
            target: p.target,
            key: p.key,
        })
        .collect()
}

impl Sheet {
    /// Points of a day: its runs in sheet order, each with its setups and takes.
    pub fn points_of_day(&self, day_id: Uuid) -> Result<Vec<Point>, VfxError> {
        self.day(day_id)?;

        Ok(self
            .runs_of(day_id)
            .flat_map(|run| self.run_points(run))
            .collect())
    }

    /// Points of a run: its own, then each setup's and its takes'.
    pub fn points_of_run(&self, run_id: Uuid) -> Result<Vec<Point>, VfxError> {
        Ok(self.run_points(self.run(run_id)?))
    }

    /// Points of a setup and its takes.
    pub fn points_of_setup(&self, setup_id: Uuid) -> Result<Vec<Point>, VfxError> {
        Ok(self.setup_points(self.setup(setup_id)?))
    }

    fn run_points(&self, run: &Run) -> Vec<Point> {
        let mut out = run_own(run);
        for setup in self.setups_of(run.id) {
            out.extend(self.setup_points(setup));
        }

        out
    }

    fn setup_points(&self, setup: &Setup) -> Vec<Point> {
        let mut out = setup_own(setup);
        for take in self.takes_of(setup.id) {
            out.extend(take_own(take));
        }

        out
    }
}

/// Builds the points of one entity; keeps the target and the long argument list out of sight.
struct Builder {
    target: Target,
    out: Vec<Point>,
}

impl Builder {
    fn new(kind: Kind, id: Uuid) -> Self {
        Self {
            target: Target { kind, id },
            out: Vec::new(),
        }
    }

    fn add(&mut self, section: Section, key: &'static str, done: bool) {
        self.push(section, key, done, false);
    }

    fn need(&mut self, section: Section, key: &'static str, done: bool) {
        self.push(section, key, done, true);
    }

    fn push(&mut self, section: Section, key: &'static str, done: bool, required: bool) {
        self.out.push(Point {
            target: self.target,
            section,
            key,
            done,
            required,
        });
    }
}

fn filled(text: &Option<String>) -> bool {
    text.as_deref().is_some_and(|t| !t.trim().is_empty())
}

fn run_own(run: &Run) -> Vec<Point> {
    let mut b = Builder::new(Kind::Run, run.id);
    let Scan {
        in_light,
        pattern,
        osmo,
        nikon,
        color_card,
        ..
    } = run.scan;
    b.add(Section::Scan, Scan::IN_LIGHT, in_light);
    b.add(Section::Scan, Scan::PATTERN, pattern);
    b.add(Section::Scan, Scan::OSMO, osmo);
    b.add(Section::Scan, Scan::NIKON, nikon);
    b.add(Section::Scan, Scan::COLOR_CARD, color_card);

    let h: &Hdri = &run.hdri;
    b.add(Section::Hdri, Hdri::FIXED_ISO_WB, h.fixed_iso_wb);
    b.add(Section::Hdri, Hdri::COLOR_CARD, h.color_card);
    b.add(Section::Hdri, Hdri::POSITION, filled(&h.position));
    b.add(Section::Hdri, Hdri::SHUTTER, !h.shutter_s.is_empty());
    b.add(Section::Hdri, Hdri::FIRST_FILE, filled(&h.first_file));
    b.add(Section::Hdri, Hdri::LAST_FILE, filled(&h.last_file));
    b.add(Section::Hdri, Hdri::TIME, h.time.is_some());

    let a: &AfterShoot = &run.after;
    b.add(Section::AfterShoot, AfterShoot::FOLDERS, a.folders);
    b.add(Section::AfterShoot, AfterShoot::BACKUP, a.backup);
    b.add(Section::AfterShoot, AfterShoot::CLEAN_PLATE, a.clean_plate);

    b.out
}

fn setup_own(s: &Setup) -> Vec<Point> {
    let mut b = Builder::new(Kind::Setup, s.id);

    // Rig. A custom squeeze is only an answer with its factor.
    let optics_done = match s.optics {
        None => false,
        Some(Optik::CustomSqueeze) => s.squeeze.is_some(),
        Some(_) => true,
    };
    let profile_done = s
        .hero_profile
        .as_ref()
        .is_some_and(|p| p.export().is_some());
    b.need(Section::Rig, Setup::LENS, s.lens_id.is_some());
    b.need(Section::Rig, Setup::FOCAL, s.focal_mm.is_some());
    b.need(Section::Rig, Setup::OPTICS, optics_done);
    b.need(Section::Rig, Setup::HERO_PROFILE, profile_done);
    b.add(Section::Rig, Setup::MOVEMENT, s.movement.is_some());
    if s.movement == Some(Bewegung::Tripod) {
        b.need(Section::Rig, Setup::HEIGHT, s.height_cm.is_some());
    }

    // Witness.
    b.need(
        Section::Witness,
        Setup::OSMO_PROFILE,
        s.osmo_profile.is_some(),
    );
    b.add(Section::Witness, Setup::OSMO_LENS, s.osmo_lens.is_some());
    b.add(Section::Witness, Setup::OSMO_FIXED, s.osmo_fixed);
    b.add(Section::Witness, Setup::RING_WHOLE, s.ring_whole);

    // Focus ring.
    b.add(Section::FocusRing, Setup::RING_KIND, s.ring.kind.is_some());
    b.add(
        Section::FocusRing,
        Setup::RING_CARRIER,
        s.ring.carrier.is_some(),
    );
    b.add(
        Section::FocusRing,
        Setup::RING_DIAMETER,
        s.ring.diameter_mm.is_some(),
    );
    b.add(
        Section::FocusRing,
        Setup::RING_STROKE,
        s.ring.stroke_mm.is_some(),
    );
    if s.ring.kind == Some(FokusringArt::Engraved) {
        b.add(Section::FocusRing, Setup::RING_SWEEP, s.ring_sweep);
    }
    b.add(Section::FocusRing, Setup::RING_IN_KLECKS, s.ring_in_klecks);

    b.out
}

fn take_own(t: &Take) -> Vec<Point> {
    let mut b = Builder::new(Kind::Take, t.id);
    b.need(Section::Takes, Take::HERO_CLIP, filled(&t.hero_clip));
    b.need(Section::Takes, Take::OSMO_CLIP, filled(&t.osmo_clip));
    b.add(Section::Takes, Take::PATTERN_NEAR, t.pattern_near);
    b.add(Section::Takes, Take::CLAP, t.clap_audible);

    b.out
}
