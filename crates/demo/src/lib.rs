//! Writes the demo world's data sheet (`demo/world.json`, section `set`, synced from
//! shrippen.github.io/demo) into a data folder, through the app's own session, so the files
//! are exactly what the app saves. A development tool: nothing of it ships.
//!
//! ```text
//! world.json ──► World ──► Session (days, takes, splats) ──► <data folder>
//! ```
//!
//! The world holds every value; this crate only maps them to the session's calls.

mod clock;
mod error;
mod world;

use std::collections::HashMap;
use std::path::Path;

use companion_services::{Language, Session};
use serde_json::{json, Map, Value};
use uuid::Uuid;

pub use clock::DemoClock;
pub use error::DemoError;
use world::{Day, Lens, Splat, Take, World};

/// The theme the demo starts in; the app's default.
const THEME: &str = "dark";
/// Standard fields whose value names something the session knows by id.
const LENS_FIELD: &str = "lens";
const FILTER_FIELD: &str = "filter";
/// The kinds `set_value` takes.
const TAKE: &str = "take";
const SPLAT: &str = "splat";

/// What the demo writes into: where the app keeps its data, and its outbox.
#[derive(Debug)]
pub struct Folders<'a> {
    pub data: &'a Path,
    pub outbox: &'a Path,
}

/// Writes the world's project in `lang` (`de` or `en`); `today` is `YYYY-MM-DD` or the clock's.
pub fn write(
    world: &str,
    lang: &str,
    folders: &Folders,
    clock: DemoClock,
    today: Option<&str>,
) -> Result<(), DemoError> {
    let language = Language::from_code(lang).ok_or_else(|| DemoError::BadLang(lang.to_string()))?;
    let today = clock.today(today)?;
    let World { set } = serde_json::from_str(world)?;

    let mut session = Session::open(folders.data, folders.outbox, Box::new(clock), language)?;
    session.set_prefs(THEME, lang)?;
    session.add_project(&set.project.pick(lang)?)?;

    let mut lenses = HashMap::new();
    for lens in &set.lenses {
        lenses.insert(lens.id.clone(), make_lens(&mut session, lens)?);
    }

    for day in &set.days {
        let date = clock::day_of(&day.date, today)?;
        write_day(&mut session, &set.picture, day, &date, &lenses, lang)?;
    }

    Ok(())
}

fn make_lens(session: &mut Session, lens: &Lens) -> Result<Uuid, DemoError> {
    let details = json!({"focal_mm": lens.focal_mm, "optics": lens.optics});

    Ok(session.make_lens(&lens.name, &details)?)
}

fn write_day(
    session: &mut Session,
    picture: &str,
    day: &Day,
    date: &str,
    lenses: &HashMap<String, Uuid>,
    lang: &str,
) -> Result<(), DemoError> {
    let name = day.name.pick(lang)?;
    let id = session.add_day(&name)?.id();
    session.edit_day(id, &name, date)?;

    let mut splats = HashMap::new();
    for splat in &day.splats {
        splats.insert(
            splat.id.clone(),
            write_splat(session, id, splat, date, lang)?,
        );
    }

    let mut previous: Option<(Uuid, &Take)> = None;
    for take in &day.takes {
        let values = fit_values(session, &take.values, lenses)?;
        let made = make_take(session, (id, picture), previous, take, &values)?;
        session.set_time(made, &format!("{date} {}", take.time))?;
        if let Some(name) = &take.splat {
            let splat = splats.get(name).ok_or_else(|| missing("splat", name))?;
            session.set_take_splat(made, Some(*splat))?;
        }
        previous = Some((made, take));
    }

    Ok(())
}

/// The take as the person would open it: the day's first, the next of a setup, or a new setup.
fn make_take(
    session: &mut Session,
    (day, picture): (Uuid, &str),
    previous: Option<(Uuid, &Take)>,
    take: &Take,
    values: &Value,
) -> Result<Uuid, DemoError> {
    let Some((before, last)) = previous else {
        return Ok(session.open_first(day, picture, &take.setup, values)?);
    };
    if last.setup != take.setup {
        return Ok(session.open_setup(before, picture, &take.setup, values)?);
    }

    let next = session.next_take(before)?;
    set_values(session, next, values)?;

    Ok(next)
}

fn write_splat(
    session: &mut Session,
    day: Uuid,
    splat: &Splat,
    date: &str,
    lang: &str,
) -> Result<Uuid, DemoError> {
    let id = session.add_splat(day)?;
    session.set_splat_room(id, &splat.room.pick(lang)?)?;
    session.set_splat_light(id, &splat.light.pick(lang)?)?;
    session.set_splat_time(id, &format!("{date} {}", splat.time))?;
    for (field, on) in &splat.checks {
        session.set_value(SPLAT, id, field, Value::Bool(*on))?;
    }

    Ok(id)
}

/// The values of a take with the ids the session knows: a lens by its id in the world, filters
/// by their names in the project's list.
fn fit_values(
    session: &Session,
    values: &Map<String, Value>,
    lenses: &HashMap<String, Uuid>,
) -> Result<Value, DemoError> {
    let mut fitted = values.clone();

    if let Some(Value::String(name)) = values.get(LENS_FIELD) {
        let id = lenses.get(name).ok_or_else(|| missing("lens", name))?;
        fitted.insert(LENS_FIELD.to_string(), Value::String(id.to_string()));
    }

    if let Some(Value::Array(uses)) = values.get(FILTER_FIELD) {
        let mut ids = Vec::new();
        for item in uses {
            ids.push(filter_use(session, item)?);
        }
        fitted.insert(FILTER_FIELD.to_string(), Value::Array(ids));
    }

    Ok(Value::Object(fitted))
}

/// `{filter: "ND", strength: "0.6"}` with the filter's name turned into its id.
fn filter_use(session: &Session, item: &Value) -> Result<Value, DemoError> {
    let name = item
        .get("filter")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let found = session.filter_list().into_iter().find(|f| f.name == name);
    let filter = found.ok_or_else(|| missing("filter", name))?;

    Ok(json!({"filter": filter.id.to_string(), "strength": item.get("strength")}))
}

/// Each value on a take that is not its first of a setup.
fn set_values(session: &mut Session, take: Uuid, values: &Value) -> Result<(), DemoError> {
    let Some(map) = values.as_object() else {
        return Ok(());
    };
    for (field, value) in map {
        session.set_value(TAKE, take, field, value.clone())?;
    }

    Ok(())
}

fn missing(what: &'static str, name: &str) -> DemoError {
    DemoError::Missing {
        what,
        name: name.to_string(),
    }
}
