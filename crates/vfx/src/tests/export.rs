use uuid::Uuid;

use super::*;

// ---- exports ----

const SPEC_EXAMPLE: &str = r#"
schema: 1
take: Take3
einstellung: {szene: "12", einstellung: "4", drehtag: "DT05", datum: "2026-12-03"}
hero:
  datei: DSC_6531.MP4
  farbraum: "N-Log N-Gamut"
  iso: 800
  weissabgleich_k: 3200
  fps: 25
  shutter: "180°"
objektiv:
  name: "SIRUI 75 mm 1,33x"
  brennweite_mm: 75
  anamorph: true
  squeeze: 1.33
  blende: 2.8
kamera:
  bewegung: stativ
  hoehe_cm: 142
witness:
  datei: CAM_20261203221500_0003_D.OSV
  farbraum: "DJI D-Log M (gemessen)"
fokusring:
  art: band
  durchmesser_mm: 78
  strich_mm: 0.5
  traeger: tape
  osmo_objektiv: 1
  notiz: ""
muster: {von_s: 0.0, bis_s: 6.0}
versatz_s: null
vfx:
  - {art: geist, frames: [450, 603], was: "Hand durchscheinend"}
haken:
  muster_nah_an_osmo: true
  klappe_hoerbar: true
  brauchbar: true
hdri:
  position: "Tischmitte"
  hoehe_cm: 120
  iso: 100
  weissabgleich_k: 3200
  belichtungszeiten_s: [0.0005, 0.002, 0.008, 0.033, 0.125, 0.5]
  dateien: ["CAM_20261203220100_0001_D.JPG", "CAM_20261203220110_0006_D.JPG"]
scan:
  uhrzeit: "2026-12-03T21:30"
  im_drehlicht: true
  muster_im_scan: true
notizen: ""
"#;

/// Every number as a float, so `75` and `75.0` compare equal.
fn norm(v: serde_yaml_ng::Value) -> serde_yaml_ng::Value {
    use serde_yaml_ng::Value;
    match v {
        Value::Number(n) => Value::Number(n.as_f64().unwrap().into()),
        Value::Sequence(s) => Value::Sequence(s.into_iter().map(norm).collect()),
        Value::Mapping(m) => Value::Mapping(m.into_iter().map(|(k, v)| (k, norm(v))).collect()),
        other => other,
    }
}

/// Key paths in file order.
fn key_paths(v: &serde_yaml_ng::Value, prefix: &str, out: &mut Vec<String>) {
    use serde_yaml_ng::Value;
    match v {
        Value::Mapping(m) => {
            for (k, v) in m {
                let path = format!("{prefix}/{}", k.as_str().unwrap());
                out.push(path.clone());
                key_paths(v, &path, out);
            }
        }
        Value::Sequence(s) => {
            for item in s {
                key_paths(item, &format!("{prefix}[]"), out);
            }
        }
        _ => {}
    }
}

#[test]
fn take_yaml_is_the_schema_of_6_1() {
    let (sheet, take) = spec_sheet();
    let text = take_yaml(&sheet, take).unwrap();
    let got: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();
    let want: serde_yaml_ng::Value = serde_yaml_ng::from_str(SPEC_EXAMPLE).unwrap();
    let (mut got_keys, mut want_keys) = (Vec::new(), Vec::new());
    key_paths(&got, "", &mut got_keys);
    key_paths(&want, "", &mut want_keys);

    assert_eq!(got_keys, want_keys);
    assert_eq!(norm(got), norm(want));
}

#[test]
fn take_yaml_golden_text() {
    let (sheet, take) = spec_sheet();

    assert_eq!(take_yaml(&sheet, take).unwrap(), GOLDEN);
}

#[test]
fn take_yaml_spherical_and_empty_values_are_null() {
    let (mut sheet, take) = spec_sheet();
    sheet.lenses[0].optics = Some(Optik::Spherical);
    let (setup, lens) = (sheet.setups[0].id, sheet.lenses[0].id);
    sheet.apply_lens(setup, lens, at(STAMP_A)).unwrap();
    sheet.setups[0].movement = Some(Bewegung::Hand);
    sheet.setups[0].iso = None;
    sheet.runs[0].scan.time = None;
    let text = take_yaml(&sheet, take).unwrap();
    let v: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();

    assert_eq!(v["objektiv"]["anamorph"], serde_yaml_ng::Value::Bool(false));
    assert!(v["objektiv"]["squeeze"].is_null());
    assert!(v["kamera"]["hoehe_cm"].is_null());
    assert!(v["hero"]["iso"].is_null());
    assert!(v["scan"]["uhrzeit"].is_null());
    assert!(text.contains("squeeze: null"));
}

#[test]
fn csv_has_header_and_one_row_per_take() {
    let fx = fixture();
    let csv = takes_csv(&fx.sheet, fx.runs[0]).unwrap();
    let lines: Vec<_> = csv.lines().collect();

    assert_eq!(lines.len(), 1 + 6);
    assert!(lines[0].starts_with("scene,setup,take,time,hero_clip,osmo_clip"));
    assert!(lines[1].starts_with("12,4,Take1,2026-12-03T21:30:00+01:00,DSC_6529.MP4,CAM_"));
    assert!(!csv.contains(';'));
}

#[test]
fn csv_quotes_notes_with_commas_and_vfx_tasks() {
    let mut fx = fixture();
    fx.sheet.takes[0].notes = "a, \"b\"".to_string();
    fx.sheet.takes[0].vfx = vec![VfxTask {
        art: VfxArt::Ghost,
        from_frame: Some(450),
        to_frame: Some(603),
        text: "Hand".to_string(),
    }];
    let csv = takes_csv(&fx.sheet, fx.runs[0]).unwrap();

    assert!(csv.contains(",geist 450-603 Hand,,\"a, \"\"b\"\"\"\n"));
}

#[test]
fn json_holds_the_run_with_ids_and_timestamps() {
    let fx = fixture();
    let json = sheet_json(&fx.sheet, fx.runs[0]).unwrap();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();

    assert_eq!(v["schema"], 1);
    assert_eq!(v["runs"].as_array().unwrap().len(), 1);
    assert_eq!(v["setups"].as_array().unwrap().len(), 2);
    assert_eq!(v["takes"].as_array().unwrap().len(), 6);
    assert_eq!(v["lenses"].as_array().unwrap().len(), 2);
    assert_eq!(v["days"][0]["name"], "DT05");
    assert_eq!(v["runs"][0]["id"], fx.runs[0].to_string());
    assert_eq!(v["runs"][0]["created"], STAMP_A);
    assert_eq!(v["takes"][0]["hero_clip"], "DSC_6529.MP4");
    assert!(restore(&json).is_ok());
}

/// Entries of a stored ZIP, read back through the local headers.
fn unzip(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let u16_at = |at: usize| usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let mut out = Vec::new();
    let mut at = 0;
    while u32_at(at) == 0x0403_4B50 {
        let (size, name_len, extra) = (u32_at(at + 18), u16_at(at + 26), u16_at(at + 28));
        let name = String::from_utf8(bytes[at + 30..at + 30 + name_len].to_vec()).unwrap();
        let data_at = at + 30 + name_len + extra;
        out.push((name, bytes[data_at..data_at + size].to_vec()));
        at = data_at + size;
    }

    out
}

#[test]
fn zip_has_the_tree_of_lf_70() {
    let fx = fixture();
    let zip = run_zip(&fx.sheet, fx.runs[0]).unwrap();
    let names: Vec<_> = unzip(&zip).into_iter().map(|(n, _)| n).collect();

    assert_eq!(names[0], "Saal_Nacht/Splat/Nikon/.keep");
    assert_eq!(names[1], "Saal_Nacht/Splat/Osmo/.keep");
    assert!(names.contains(&"Saal_Nacht/Takes/Take1/take.yaml".to_string()));
    assert!(names.contains(&"Saal_Nacht/Takes/Take3/take.yaml".to_string()));
    // Setup 5 repeats Take1..Take3: made unique by scene and setup.
    assert!(names.contains(&"Saal_Nacht/Takes/Take1_12_5/take.yaml".to_string()));
    assert!(names.contains(&"Saal_Nacht/datenblatt.json".to_string()));
    assert!(names.contains(&"Saal_Nacht/takes.csv".to_string()));
    assert_eq!(names.len(), 2 + 6 + 2);
}

#[test]
fn acceptance_day_exports_8_takes_with_all_keys() {
    let fx = fixture();
    let (spec, _) = spec_sheet();
    let (spec_take, _) = (spec.takes[0].id, ());
    let want: serde_yaml_ng::Value = serde_yaml_ng::from_str(SPEC_EXAMPLE).unwrap();
    let mut want_keys = Vec::new();
    key_paths(&want, "", &mut want_keys);
    let mut yamls = 0;

    for run in fx.runs {
        for (name, data) in unzip(&run_zip(&fx.sheet, run).unwrap()) {
            if !name.ends_with("/take.yaml") {
                continue;
            }
            yamls += 1;
            let v: serde_yaml_ng::Value = serde_yaml_ng::from_slice(&data).unwrap();
            let mut keys = Vec::new();
            key_paths(&v, "", &mut keys);
            // `vfx:` has no entries here, so its two inner keys are not in the file.
            keys.extend(["/vfx[]/art", "/vfx[]/frames", "/vfx[]/was"].map(String::from));
            keys.sort();
            let mut expected = want_keys.clone();
            expected.sort();
            assert_eq!(keys, expected, "{name}");
        }
    }
    let _ = spec_take;

    assert_eq!(yamls, 8);
}

#[test]
fn zip_of_unknown_run_is_an_error() {
    let fx = fixture();

    assert!(matches!(
        run_zip(&fx.sheet, Uuid::new_v4()),
        Err(VfxError::NotFound { .. })
    ));
}

#[test]
fn zip_folder_names_cannot_leave_the_tree() {
    let mut fx = fixture();
    fx.sheet.runs[0].name = "../x/y".to_string();
    fx.sheet.takes[0].name = "a/b".to_string();
    let names: Vec<_> = unzip(&run_zip(&fx.sheet, fx.runs[0]).unwrap())
        .into_iter()
        .map(|(n, _)| n)
        .collect();

    assert!(names.iter().all(|n| n.starts_with("_x_y/")));
    assert!(names.contains(&"_x_y/Takes/a_b/take.yaml".to_string()));
}

#[test]
fn sheet_survives_a_yaml_round_trip() {
    let mut fx = fixture();
    fx.sheet.setups[0].hero_profile = Some(Profil::Custom("Rec.709".to_string()));
    fx.sheet.setups[1].hero_profile = Some(Profil::NLog);
    fx.sheet.runs[0].scan.time = Some(at("2026-12-03T21:30:00-05:00"));
    let yaml = serde_yaml_ng::to_string(&fx.sheet).unwrap();
    let back: Sheet = serde_yaml_ng::from_str(&yaml).unwrap();

    assert_eq!(back, fx.sheet);
    assert!(yaml.contains("schema: 1"));
    assert!(yaml.contains("scan_gap_h: 2.0"));
}

#[test]
fn backup_round_trip_and_schema_check() {
    let fx = fixture();
    let json = backup_json(&fx.sheet).unwrap();

    assert_eq!(restore(&json).unwrap(), fx.sheet);

    let newer = json.replacen("\"schema\": 1", "\"schema\": 2", 1);

    assert!(matches!(
        restore(&newer),
        Err(VfxError::SchemaTooNew { found: 2, max: 1 })
    ));
    assert!(matches!(restore("{}"), Err(VfxError::NoSchema)));
    assert!(matches!(restore("nope"), Err(VfxError::Json(_))));
}

#[test]
fn merge_adds_new_ids_and_newer_changes_win() {
    let fx = fixture();
    let mut theirs = fx.sheet.clone();
    let mut mine = fx.sheet.clone();
    let later = at("2026-12-04T09:00:00+01:00");
    let earlier = at("2026-12-01T09:00:00+01:00");

    theirs.runs[0].room = "newer".to_string();
    theirs.runs[0].changed = later;
    theirs.runs[1].room = "older".to_string();
    theirs.runs[1].changed = earlier;
    let extra = Lens::new("Extra", later);
    let extra_id = extra.id;
    theirs.lenses.push(extra);
    mine.runs[1].changed = at(STAMP_A);

    merge(&mut mine, theirs);

    assert_eq!(mine.runs[0].room, "newer");
    assert_eq!(mine.runs[1].room, "Saal");
    assert!(mine.lens(extra_id).is_ok());
    assert_eq!(mine.takes.len(), 8);
    assert_eq!(mine.setups.len(), 3);
}

/// Not the comments and flow style of 6.1, but the same keys, order and values; strings quoted.
const GOLDEN: &str = r#"schema: 1
take: "Take3"
einstellung:
  szene: "12"
  einstellung: "4"
  drehtag: "DT05"
  datum: "2026-12-03"
hero:
  datei: "DSC_6531.MP4"
  farbraum: "N-Log N-Gamut"
  iso: 800
  weissabgleich_k: 3200
  fps: 25.0
  shutter: "180°"
objektiv:
  name: "SIRUI 75 mm 1,33x"
  brennweite_mm: 75.0
  anamorph: true
  squeeze: 1.33
  blende: 2.8
kamera:
  bewegung: "stativ"
  hoehe_cm: 142.0
witness:
  datei: "CAM_20261203221500_0003_D.OSV"
  farbraum: "DJI D-Log M (gemessen)"
fokusring:
  art: "band"
  durchmesser_mm: 78.0
  strich_mm: 0.5
  traeger: "tape"
  osmo_objektiv: 1
  notiz: ""
muster:
  von_s: 0.0
  bis_s: 6.0
versatz_s: null
vfx:
- art: "geist"
  frames:
  - 450
  - 603
  was: "Hand durchscheinend"
haken:
  muster_nah_an_osmo: true
  klappe_hoerbar: true
  brauchbar: true
hdri:
  position: "Tischmitte"
  hoehe_cm: 120.0
  iso: 100
  weissabgleich_k: 3200
  belichtungszeiten_s:
  - 0.0005
  - 0.002
  - 0.008
  - 0.033
  - 0.125
  - 0.5
  dateien:
  - "CAM_20261203220100_0001_D.JPG"
  - "CAM_20261203220110_0006_D.JPG"
scan:
  uhrzeit: "2026-12-03T21:30"
  im_drehlicht: true
  muster_im_scan: true
notizen: ""
"#;

/// Writes take.yaml files and a ZIP into the directory of `EXPORT_DIR` for a check with
/// PyYAML and `zipfile`: `EXPORT_DIR=<dir> cargo test -p companion-vfx -- --ignored`.
/// `take.yaml` is the spec take, `lookalike-<n>.yaml` has free text YAML 1.1 misreads.
#[test]
#[ignore = "writes files for the PyYAML check"]
fn write_exports_for_python() {
    let dir = std::path::PathBuf::from(std::env::var("EXPORT_DIR").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let (mut sheet, take) = spec_sheet();
    std::fs::write(dir.join("take.yaml"), take_yaml(&sheet, take).unwrap()).unwrap();

    for (n, value) in LOOKALIKES.iter().enumerate() {
        sheet.takes[0].notes = value.to_string();
        sheet.setups[0].shutter = Some(value.to_string());
        sheet.setups[0].number = value.to_string();
        let name = format!("lookalike-{n}.yaml");
        std::fs::write(dir.join(name), take_yaml(&sheet, take).unwrap()).unwrap();
    }

    sheet.takes[0].notes = "erste Zeile\ndatum: 2026-12-03 falsch".to_string();
    sheet.setups[0].scene = "2026-12-03 \"Nacht\"".to_string();
    std::fs::write(dir.join("hard.yaml"), take_yaml(&sheet, take).unwrap()).unwrap();

    let fx = fixture();
    std::fs::write(dir.join("run.zip"), run_zip(&fx.sheet, fx.runs[0]).unwrap()).unwrap();
}

/// Free text that YAML 1.1 loaders read as a bool, date, sexagesimal or int.
const LOOKALIKES: [&str; 5] = ["no", "on", "2026-12-03", "1:30", "1_000"];

#[test]
fn multiline_note_round_trips() {
    let (mut sheet, take) = spec_sheet();
    let note = "erste Zeile\ndatum: 2026-12-03 falsch";
    sheet.takes[0].notes = note.to_string();
    let text = take_yaml(&sheet, take).unwrap();
    let v: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();

    assert_eq!(v["notizen"].as_str(), Some(note));
}

#[test]
fn scene_with_quotes_parses() {
    let (mut sheet, take) = spec_sheet();
    let scene = "2026-12-03 \"Nacht\"";
    sheet.setups[0].scene = scene.to_string();
    let text = take_yaml(&sheet, take).unwrap();
    let v: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();

    assert_eq!(v["einstellung"]["szene"].as_str(), Some(scene));
}

#[test]
fn lookalike_strings_are_double_quoted() {
    for value in LOOKALIKES {
        let (mut sheet, take) = spec_sheet();
        sheet.takes[0].notes = value.to_string();
        sheet.setups[0].shutter = Some(value.to_string());
        sheet.setups[0].number = value.to_string();
        let text = take_yaml(&sheet, take).unwrap();

        for line in [
            format!("notizen: \"{value}\"\n"),
            format!("  shutter: \"{value}\"\n"),
            format!("einstellung: \"{value}\"\n"),
        ] {
            assert!(text.contains(&line), "{value}: {line:?} missing in\n{text}");
        }
    }
}

#[test]
fn every_string_is_double_quoted() {
    let (sheet, take) = spec_sheet();
    let text = take_yaml(&sheet, take).unwrap();

    assert!(text.contains("  datum: \"2026-12-03\"\n"));
    assert!(text.contains("  uhrzeit: \"2026-12-03T21:30\"\n"));
    assert!(text.contains("take: \"Take3\"\n"));
}

#[test]
fn run_folder_replaces_what_a_file_name_cannot_hold() {
    let (mut sheet, _) = spec_sheet();
    sheet.runs[0].name = "Saal:Nacht".to_string();
    let names: Vec<_> = unzip(&run_zip(&sheet, sheet.runs[0].id).unwrap())
        .into_iter()
        .map(|(n, _)| n)
        .collect();

    assert_eq!(run_folder(&sheet.runs[0]), "Saal_Nacht");
    assert!(names.iter().all(|n| n.starts_with("Saal_Nacht/")));
}
