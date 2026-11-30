//! `take.yaml`, exactly the schema of Lastenheft 6.1 (LF-71): German keys, in that order,
//! numbers with a point, missing values `null`. The structs below are that schema; their
//! field order is the file's key order.

use serde::Serialize;
use serde_yaml_ng::{Mapping, Value};
use uuid::Uuid;

use crate::choices::{Bewegung, Optik};
use crate::error::VfxError;
use crate::model::{Run, Setup, Sheet, Take, SCHEMA};

const INDENT: usize = 2;

#[derive(Serialize)]
struct TakeFile {
    schema: u32,
    take: String,
    einstellung: Einstellung,
    hero: Hero,
    objektiv: Objektiv,
    kamera: Kamera,
    witness: Witness,
    fokusring: Fokusring,
    muster: Muster,
    versatz_s: Option<f64>,
    vfx: Vec<VfxEntry>,
    haken: Haken,
    hdri: HdriOut,
    scan: ScanOut,
    notizen: String,
}

#[derive(Serialize)]
struct Einstellung {
    szene: String,
    einstellung: String,
    drehtag: String,
    datum: String,
}

#[derive(Serialize)]
struct Hero {
    datei: Option<String>,
    farbraum: Option<String>,
    iso: Option<u32>,
    weissabgleich_k: Option<u32>,
    fps: Option<f64>,
    shutter: Option<String>,
}

#[derive(Serialize)]
struct Objektiv {
    name: Option<String>,
    brennweite_mm: Option<f64>,
    anamorph: bool,
    squeeze: Option<f64>,
    blende: Option<f64>,
}

#[derive(Serialize)]
struct Kamera {
    bewegung: Option<&'static str>,
    hoehe_cm: Option<f64>,
}

#[derive(Serialize)]
struct Witness {
    datei: Option<String>,
    farbraum: Option<&'static str>,
}

#[derive(Serialize)]
struct Fokusring {
    art: Option<&'static str>,
    durchmesser_mm: Option<f64>,
    strich_mm: Option<f64>,
    traeger: Option<&'static str>,
    osmo_objektiv: Option<u8>,
    notiz: String,
}

#[derive(Serialize)]
struct Muster {
    von_s: Option<f64>,
    bis_s: Option<f64>,
}

#[derive(Serialize)]
struct VfxEntry {
    art: &'static str,
    frames: [Option<u32>; 2],
    was: String,
}

#[derive(Serialize)]
struct Haken {
    muster_nah_an_osmo: bool,
    klappe_hoerbar: bool,
    brauchbar: bool,
}

#[derive(Serialize)]
struct HdriOut {
    position: Option<String>,
    hoehe_cm: Option<f64>,
    iso: Option<u32>,
    weissabgleich_k: Option<u32>,
    belichtungszeiten_s: Vec<f64>,
    dateien: Vec<String>,
}

#[derive(Serialize)]
struct ScanOut {
    uhrzeit: Option<String>,
    im_drehlicht: bool,
    muster_im_scan: bool,
}

/// The `take.yaml` of one take; hdri and scan come from its run.
pub fn take_yaml(sheet: &Sheet, take_id: Uuid) -> Result<String, VfxError> {
    let take = sheet.take(take_id)?;
    let setup = sheet.setup(take.setup_id)?;
    let run = sheet.run(setup.run_id)?;
    let day = sheet.day(run.day_id)?;
    let lens_name = setup
        .lens_id
        .and_then(|id| sheet.lens(id).ok())
        .map(|l| l.name.clone());

    let file = TakeFile {
        schema: SCHEMA,
        take: take.name.clone(),
        einstellung: Einstellung {
            szene: setup.scene.clone(),
            einstellung: setup.number.clone(),
            drehtag: day.name.clone(),
            datum: day.date.to_string(),
        },
        hero: hero(take, setup),
        objektiv: objektiv(setup, lens_name),
        kamera: Kamera {
            bewegung: setup.movement.as_ref().map(Bewegung::export),
            // Only meaningful for a tripod (6.1).
            hoehe_cm: setup
                .height_cm
                .filter(|_| setup.movement == Some(Bewegung::Tripod)),
        },
        witness: Witness {
            datei: take.osmo_clip.clone(),
            farbraum: setup.osmo_profile.as_ref().map(|p| p.export()),
        },
        fokusring: Fokusring {
            art: setup.ring.kind.as_ref().map(|k| k.export()),
            durchmesser_mm: setup.ring.diameter_mm,
            strich_mm: setup.ring.stroke_mm,
            traeger: setup.ring.carrier.as_ref().map(|c| c.export()),
            osmo_objektiv: setup.osmo_lens.as_ref().map(|l| l.export()),
            notiz: setup.ring_note.clone(),
        },
        muster: Muster {
            von_s: take.pattern_from_s,
            bis_s: take.pattern_to_s,
        },
        versatz_s: take.offset_s,
        vfx: take
            .vfx
            .iter()
            .map(|t| VfxEntry {
                art: t.art.export(),
                frames: [t.from_frame, t.to_frame],
                was: t.text.clone(),
            })
            .collect(),
        haken: Haken {
            muster_nah_an_osmo: take.pattern_near,
            klappe_hoerbar: take.clap_audible,
            brauchbar: take.useful,
        },
        hdri: hdri(run),
        scan: ScanOut {
            uhrzeit: run.scan.time.map(|t| t.local_minute()),
            im_drehlicht: run.scan.in_light,
            muster_im_scan: run.scan.pattern,
        },
        notizen: take.notes.clone(),
    };

    Ok(emit(&serde_yaml_ng::to_value(&file)?))
}

fn hero(take: &Take, setup: &Setup) -> Hero {
    Hero {
        datei: take.hero_clip.clone(),
        farbraum: setup.hero_profile.as_ref().and_then(|p| p.export()),
        iso: setup.iso,
        weissabgleich_k: setup.white_balance_k,
        fps: setup.fps,
        shutter: setup.shutter.clone(),
    }
}

/// A spherical (or unset) lens is `anamorph: false, squeeze: null`.
fn objektiv(setup: &Setup, name: Option<String>) -> Objektiv {
    let squeeze = setup.optics.and_then(|o| o.squeeze(setup.squeeze));

    Objektiv {
        name,
        brennweite_mm: setup.focal_mm,
        anamorph: !matches!(setup.optics, None | Some(Optik::Spherical)),
        squeeze,
        blende: setup.aperture,
    }
}

fn hdri(run: &Run) -> HdriOut {
    let h = &run.hdri;
    let files = [&h.first_file, &h.last_file];

    HdriOut {
        position: h.position.clone(),
        hoehe_cm: h.height_cm,
        iso: h.iso,
        weissabgleich_k: h.white_balance_k,
        belichtungszeiten_s: h.shutter_s.clone(),
        dateien: files.into_iter().flatten().cloned().collect(),
    }
}

/// Block-style YAML of a value tree: every string double-quoted (JSON escaping is valid
/// YAML), so no loader reads free text as a date, bool or number.
fn emit(value: &Value) -> String {
    let mut out = String::new();
    if let Value::Mapping(map) = value {
        emit_map(map, 0, &mut out);
    }

    out
}

fn emit_map(map: &Mapping, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    for (key, value) in map {
        out.push_str(&pad);
        out.push_str(key.as_str().unwrap_or_default());
        out.push(':');

        match value {
            Value::Mapping(m) if !m.is_empty() => {
                out.push('\n');
                emit_map(m, indent + INDENT, out);
            }
            Value::Sequence(s) if !s.is_empty() => {
                out.push('\n');
                emit_seq(s, indent, out);
            }
            Value::Sequence(_) => out.push_str(" []\n"),
            other => {
                out.push(' ');
                out.push_str(&scalar(other));
                out.push('\n');
            }
        }
    }
}

/// `- ` items at `indent`; a mapping item starts on the dash line.
fn emit_seq(seq: &[Value], indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    for item in seq {
        let Value::Mapping(map) = item else {
            out.push_str(&format!("{pad}- {}\n", scalar(item)));
            continue;
        };

        let mut body = String::new();
        emit_map(map, indent + INDENT, &mut body);
        out.push_str(&format!("{pad}- {}", &body[indent + INDENT..]));
    }
}

fn scalar(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => quote(s),
        // The structs above hold nothing else.
        _ => "null".to_string(),
    }
}

/// A double-quoted scalar. JSON leaves the YAML line breaks U+0085, U+2028, U+2029 raw.
fn quote(text: &str) -> String {
    let json = serde_json::to_string(text).unwrap_or_default();

    json.replace('\u{85}', "\\u0085")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}
