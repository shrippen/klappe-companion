//! The views: reads of the sheet turned into data ready to show, texts resolved.

use companion_vfx::{gaps, open, progress, Entity, Kind, Point, Section, Sheet, Take};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use super::labels::{self, Table};
use super::views::{
    DayView, GapView, LensItem, LensView, PointView, RunItem, RunView, SectionView, SettingsView,
    SetupItem, SetupView, StartView, TakeRow, TakeView, WarningView,
};
use crate::error::ServiceError;
use crate::session::Session;

const RUN_SECTIONS: [Section; 3] = [Section::Scan, Section::Hdri, Section::AfterShoot];
const SETUP_SECTIONS: [Section; 4] = [
    Section::Rig,
    Section::Witness,
    Section::FocusRing,
    Section::Takes,
];

impl Session {
    /// LF-02: the newest day with its runs and setups, and the setup edited last.
    pub fn start_view(&self) -> Result<StartView, ServiceError> {
        let sheet = self.sheet();
        let newest = sheet.days.iter().max_by_key(|d| (d.date, d.created));
        let day = newest.map(|d| self.day_view(d.id)).transpose()?;

        Ok(StartView {
            project: sheet.project.clone(),
            day,
            last_setup: last_edited_setup(sheet),
        })
    }

    pub fn day_view(&self, day: Uuid) -> Result<DayView, ServiceError> {
        let sheet = self.sheet();
        let d = sheet.day(day)?;
        let runs = sheet
            .runs_of(day)
            .map(|r| self.run_item(r.id))
            .collect::<Result<_, _>>()?;

        Ok(DayView {
            id: d.id,
            name: d.name.clone(),
            date: d.date.to_string(),
            labels: self.labels(labels::DAY),
            runs,
        })
    }

    pub fn run_view(&self, run: Uuid) -> Result<RunView, ServiceError> {
        let sheet = self.sheet();
        let r = sheet.run(run)?;
        let points = sheet.points_of_run(run)?;
        let setups = sheet
            .setups_of(run)
            .map(|s| self.setup_item(s.id))
            .collect::<Result<_, _>>()?;

        Ok(RunView {
            id: r.id,
            day_id: r.day_id,
            data: to_json(r)?,
            labels: self.labels(labels::RUN),
            sections: self.sections(&points, &RUN_SECTIONS, labels::RUN),
            warnings: self.warnings(run, None)?,
            setups,
        })
    }

    pub fn setup_view(&self, setup: Uuid) -> Result<SetupView, ServiceError> {
        let sheet = self.sheet();
        let s = sheet.setup(setup)?;
        let points = sheet.points_of_setup(setup)?;
        let warned = self.warnings(s.run_id, None)?;
        let takes = sheet
            .takes_of(setup)
            .map(|t| take_row(t, warned.iter().any(|w| w.take_id == t.id)))
            .collect();
        let gap_list = gaps(&points);

        Ok(SetupView {
            id: s.id,
            run_id: s.run_id,
            data: to_json(s)?,
            labels: self.labels(labels::SETUP),
            choices: self.setup_choices(),
            sections: self.sections(&points, &SETUP_SECTIONS, labels::SETUP),
            incomplete: !gap_list.is_empty(),
            gaps: self.gap_views(&gap_list)?,
            takes,
            lenses: self.lens_list(),
        })
    }

    pub fn take_view(&self, take: Uuid) -> Result<TakeView, ServiceError> {
        let sheet = self.sheet();
        let t = sheet.take(take)?;
        let setup = sheet.setup(t.setup_id)?;
        let points: Vec<Point> = sheet
            .points_of_setup(setup.id)?
            .into_iter()
            .filter(|p| p.target.id == take)
            .collect();
        let section = self.section(&points, Section::Takes, labels::TAKE);

        Ok(TakeView {
            id: t.id,
            setup_id: t.setup_id,
            data: to_json(t)?,
            labels: self.labels(labels::TAKE),
            choices: self.take_choices(),
            section,
            warnings: self.warnings(setup.run_id, Some(take))?,
        })
    }

    /// LF-62: every open point of the day, each with where to jump.
    pub fn open_list(&self, day: Uuid) -> Result<Vec<GapView>, ServiceError> {
        let points = self.sheet().points_of_day(day)?;

        self.gap_views(&open(&points))
    }

    /// LF-61: the required fields still open in the run, for the export dialog.
    pub fn run_gaps(&self, run: Uuid) -> Result<Vec<GapView>, ServiceError> {
        let points = self.sheet().points_of_run(run)?;

        self.gap_views(&gaps(&points))
    }

    pub fn lens_list(&self) -> Vec<LensItem> {
        self.sheet()
            .lenses
            .iter()
            .map(|l| LensItem {
                id: l.id,
                name: l.name.clone(),
                focal_mm: l.focal_mm,
            })
            .collect()
    }

    pub fn settings_view(&self) -> Result<SettingsView, ServiceError> {
        let sheet = self.sheet();

        Ok(SettingsView {
            project: sheet.project.clone(),
            data: to_json(&sheet.settings)?,
            labels: self.labels(labels::SETTINGS),
        })
    }

    pub fn lens_view(&self, lens: Uuid) -> Result<LensView, ServiceError> {
        let l = self.sheet().lens(lens)?;

        Ok(LensView {
            id: l.id,
            data: to_json(l)?,
            labels: self.labels(labels::LENS),
            choices: self.lens_choices(),
        })
    }

    fn run_item(&self, run: Uuid) -> Result<RunItem, ServiceError> {
        let sheet = self.sheet();
        let r = sheet.run(run)?;
        let setups = sheet
            .setups_of(run)
            .map(|s| self.setup_item(s.id))
            .collect::<Result<_, _>>()?;

        Ok(RunItem {
            id: r.id,
            name: r.name.clone(),
            room: r.room.clone(),
            setups,
        })
    }

    fn setup_item(&self, setup: Uuid) -> Result<SetupItem, ServiceError> {
        let sheet = self.sheet();
        let s = sheet.setup(setup)?;
        let points = sheet.points_of_setup(setup)?;

        Ok(SetupItem {
            id: s.id,
            scene: s.scene.clone(),
            number: s.number.clone(),
            takes: sheet.takes_of(setup).count(),
            incomplete: !gaps(&points).is_empty(),
        })
    }

    /// Scan light warnings of a run, for one take or all.
    fn warnings(&self, run: Uuid, take: Option<Uuid>) -> Result<Vec<WarningView>, ServiceError> {
        let warnings = self.sheet().scan_warnings(run)?;

        Ok(warnings
            .into_iter()
            .filter(|w| take.is_none_or(|t| t == w.take_id))
            .map(|w| WarningView {
                text: self.text(w.kind.key()).to_string(),
                take_id: w.take_id,
            })
            .collect())
    }

    fn gap_views(&self, list: &[companion_vfx::Gap]) -> Result<Vec<GapView>, ServiceError> {
        list.iter()
            .map(|g| {
                Ok(GapView {
                    text: self.text(g.key).to_string(),
                    kind: g.target.kind.into(),
                    id: g.target.id,
                    place: self.place(g.target.kind, g.target.id)?,
                })
            })
            .collect()
    }

    /// Where an entity is, as a short name: the run's name, `12/4`, `12/4 Take2`.
    fn place(&self, kind: Kind, id: Uuid) -> Result<String, ServiceError> {
        let sheet = self.sheet();

        Ok(match kind {
            Kind::Day => sheet.day(id)?.name.clone(),
            Kind::Run => sheet.run(id)?.name.clone(),
            Kind::Setup => setup_place(sheet, id)?,
            Kind::Take => {
                let take = sheet.take(id)?;
                format!("{} {}", setup_place(sheet, take.setup_id)?, take.name)
            }
        })
    }

    fn sections(&self, points: &[Point], which: &[Section], table: Table) -> Vec<SectionView> {
        which
            .iter()
            .map(|s| self.section(points, *s, table))
            .collect()
    }

    fn section(&self, points: &[Point], section: Section, table: Table) -> SectionView {
        let count = progress(points, section);
        let views = points
            .iter()
            .filter(|p| p.section == section)
            .map(|p| PointView {
                key: p.key,
                text: self.text(p.key).to_string(),
                done: p.done,
                required: p.required,
                field: labels::field_of(table, p.key),
            })
            .collect();

        SectionView {
            id: json_name(&section),
            title: self.text(section.key()).to_string(),
            done: count.done,
            total: count.total,
            complete: count.is_complete(),
            points: views,
        }
    }
}

fn to_json<T: Serialize>(item: &T) -> Result<Value, ServiceError> {
    Ok(serde_json::to_value(item)?)
}

/// The snake_case name an enum has in JSON.
fn json_name<T: Serialize>(item: &T) -> String {
    serde_json::to_value(item)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn setup_place(sheet: &Sheet, id: Uuid) -> Result<String, ServiceError> {
    let setup = sheet.setup(id)?;

    Ok(format!("{}/{}", setup.scene, setup.number))
}

fn take_row(take: &Take, warning: bool) -> TakeRow {
    let filled = |clip: &Option<String>| clip.as_deref().is_some_and(|c| !c.trim().is_empty());

    TakeRow {
        id: take.id,
        number: take.number,
        name: take.name.clone(),
        hero_clip: filled(&take.hero_clip),
        osmo_clip: filled(&take.osmo_clip),
        pattern_near: take.pattern_near,
        clap_audible: take.clap_audible,
        useful: take.useful,
        warning,
    }
}

/// The setup whose own fields or whose takes changed last.
fn last_edited_setup(sheet: &Sheet) -> Option<Uuid> {
    sheet
        .setups
        .iter()
        .max_by_key(|s| {
            let takes = sheet.takes_of(s.id).map(Entity::changed).max();
            takes.map_or(s.changed, |t| t.max(s.changed))
        })
        .map(|s| s.id)
}
