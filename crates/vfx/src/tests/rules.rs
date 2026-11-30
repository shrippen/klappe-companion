use std::collections::HashSet;

use jiff::civil::time;
use uuid::Uuid;

use super::*;

// ---- rules ----

#[test]
fn next_take_copies_values_but_not_clips_checks_or_note() {
    let mut fx = fixture();
    let now = at("2026-12-03T22:00:00+01:00");
    let mut first = fx.sheet.takes[0].clone();
    first.pattern_near = true;
    first.clap_audible = true;
    first.useful = true;
    first.notes = "note".to_string();
    first.pattern_from_s = Some(1.5);
    first.offset_s = Some(0.2);
    first.vfx = vec![VfxTask {
        art: VfxArt::Object,
        from_frame: Some(1),
        to_frame: Some(9),
        text: "x".to_string(),
    }];
    fx.sheet.takes[0] = first.clone();

    let id = fx.sheet.next_take(first.id, now).unwrap();
    let next = fx.sheet.take(id).unwrap();

    assert_eq!(next.number, 4);
    assert_eq!(next.name, "Take4");
    assert_eq!(next.time, now);
    assert_eq!(next.hero_clip.as_deref(), Some("DSC_6530.MP4"));
    assert_eq!(
        next.osmo_clip.as_deref(),
        Some("CAM_20261203221500_0002_D.OSV")
    );
    assert_eq!(
        (next.pattern_near, next.clap_audible, next.useful),
        (false, false, false)
    );
    assert_eq!(next.notes, "");
    assert_eq!(next.pattern_from_s, Some(1.5));
    assert_eq!(next.offset_s, Some(0.2));
    assert_eq!(next.vfx, first.vfx);
}

#[test]
fn next_take_leaves_unpatterned_clips_empty() {
    let mut fx = fixture();
    fx.sheet.takes[0].hero_clip = Some("Hero".to_string());
    let id = fx
        .sheet
        .next_take(fx.sheet.takes[0].id, at(STAMP_A))
        .unwrap();

    assert_eq!(fx.sheet.take(id).unwrap().hero_clip, None);
}

#[test]
fn next_take_of_unknown_id_is_an_error() {
    let mut fx = fixture();

    assert!(matches!(
        fx.sheet.next_take(Uuid::new_v4(), at(STAMP_A)),
        Err(VfxError::NotFound { .. })
    ));
}

#[test]
fn duplicate_setup_keeps_rig_and_takes_next_free_number() {
    let mut fx = fixture();
    let now = at("2026-12-03T22:00:00+01:00");

    let id = fx.sheet.duplicate_setup(fx.setups[0], now).unwrap();
    let copy = fx.sheet.setup(id).unwrap();

    // Setups 4 and 5 exist in run 1, scene 12.
    assert_eq!(copy.number, "6");
    assert_eq!(copy.lens_id, Some(fx.lenses[0]));
    assert_eq!(copy.focal_mm, Some(75.0));
    assert_eq!(copy.run_id, fx.runs[0]);
    assert_eq!(copy.created, now);
    assert_eq!(fx.sheet.takes_of(id).count(), 0);
}

#[test]
fn duplicate_run_keeps_room_and_clears_checklists() {
    let mut fx = fixture();
    let now = at("2026-12-03T22:00:00+01:00");
    fx.sheet.runs[0].scan.in_light = true;
    fx.sheet.runs[0].hdri.fixed_iso_wb = true;
    fx.sheet.runs[0].after.backup = true;

    let id = fx.sheet.duplicate_run(fx.runs[0], now).unwrap();
    let copy = fx.sheet.run(id).unwrap();

    assert_ne!(id, fx.runs[0]);
    assert_eq!((copy.room.as_str(), copy.day_id), ("Saal", fx.day));
    assert_eq!(copy.scan, Scan::default());
    assert_eq!(copy.hdri, Hdri::default());
    assert_eq!(copy.after, AfterShoot::default());
    assert_eq!(fx.sheet.setups_of(id).count(), 0);
}

#[test]
fn choosing_a_lens_fills_the_setup() {
    let mut fx = fixture();
    let s = fx.sheet.setup(fx.setups[0]).unwrap();

    assert_eq!(s.focal_mm, Some(75.0));
    assert_eq!(s.optics, Some(Optik::Anamorphic133));
    assert_eq!(s.ring.kind, Some(FokusringArt::Band));
    assert_eq!(s.ring.diameter_mm, Some(78.0));

    fx.sheet
        .apply_lens(fx.setups[0], fx.lenses[1], at(STAMP_A))
        .unwrap();
    let s = fx.sheet.setup(fx.setups[0]).unwrap();

    assert_eq!(s.focal_mm, Some(35.0));
    assert_eq!(s.optics, Some(Optik::Spherical));
    assert_eq!(s.ring, Ring::default());
}

#[test]
fn progress_counts_points_per_section() {
    let fx = fixture();
    let points = fx.sheet.points_of_run(fx.runs[0]).unwrap();

    assert_eq!(
        progress(&points, Section::Scan),
        Progress { done: 0, total: 5 }
    );
    assert_eq!(progress(&points, Section::AfterShoot).total, 3);
    assert_eq!(progress(&points, Section::Hdri).total, 7);
    assert_eq!(progress(&points, Section::Takes).total, 2 * 6 * 2);
    assert!(!progress(&points, Section::Scan).is_complete());

    let mut fx = fixture();
    fx.sheet.runs[0].after = AfterShoot {
        folders: true,
        backup: true,
        clean_plate: true,
        clean_plate_clip: None,
    };
    let points = fx.sheet.points_of_run(fx.runs[0]).unwrap();

    assert!(progress(&points, Section::AfterShoot).is_complete());
}

#[test]
fn a_section_without_points_is_not_complete() {
    assert!(!Progress { done: 0, total: 0 }.is_complete());
}

#[test]
fn required_gaps_name_what_export_needs() {
    let fx = fixture();
    let points = fx.sheet.points_of_setup(fx.setups[0]).unwrap();
    let keys: Vec<_> = gaps(&points).iter().map(|g| g.key).collect();

    // Lens, focal, optics are set by the lens; profiles are not. Clips are set.
    assert_eq!(keys, ["vfx.rig.hero_profile", "vfx.witness.profile"]);
}

#[test]
fn tripod_makes_the_height_required() {
    let mut fx = fixture();
    fx.sheet.setups[0].movement = Some(Bewegung::Tripod);
    let points = fx.sheet.points_of_setup(fx.setups[0]).unwrap();

    assert!(gaps(&points).iter().any(|g| g.key == Setup::HEIGHT));

    fx.sheet.setups[0].height_cm = Some(142.0);
    let points = fx.sheet.points_of_setup(fx.setups[0]).unwrap();

    assert!(!gaps(&points).iter().any(|g| g.key == Setup::HEIGHT));

    fx.sheet.setups[0].movement = Some(Bewegung::Hand);
    fx.sheet.setups[0].height_cm = None;
    let points = fx.sheet.points_of_setup(fx.setups[0]).unwrap();

    assert!(!points.iter().any(|p| p.key == Setup::HEIGHT));
}

#[test]
fn missing_clip_is_a_gap_on_the_take() {
    let mut fx = fixture();
    fx.sheet.takes[1].osmo_clip = None;
    let id = fx.sheet.takes[1].id;
    let found = gaps(&fx.sheet.points_of_run(fx.runs[0]).unwrap());
    let hit = found.iter().find(|g| g.key == Take::OSMO_CLIP).unwrap();

    assert_eq!(
        hit.target,
        Target {
            kind: Kind::Take,
            id
        }
    );
}

#[test]
fn open_list_of_a_day_is_in_sheet_order() {
    let fx = fixture();
    let list = open(&fx.sheet.points_of_day(fx.day).unwrap());
    let targets: Vec<_> = list.iter().map(|g| g.target.id).collect();
    let first_run = targets.iter().position(|id| *id == fx.runs[0]).unwrap();
    let first_setup = targets.iter().position(|id| *id == fx.setups[0]).unwrap();
    let second_run = targets.iter().position(|id| *id == fx.runs[1]).unwrap();

    assert_eq!(list[0].key, Scan::IN_LIGHT);
    assert!(first_run < first_setup && first_setup < second_run);
    // Every unchecked scan point of both runs is listed.
    assert_eq!(list.iter().filter(|g| g.key == Scan::OSMO).count(), 2);
    assert!(fx.sheet.points_of_day(Uuid::new_v4()).is_err());
}

#[test]
fn scan_warning_for_gap_and_for_day_night() {
    let s = Settings::default();
    let scan = at("2026-12-03T15:00:00+01:00");

    assert!(s
        .scan_light(&scan, &at("2026-12-03T16:30:00+01:00"))
        .is_empty());
    assert!(s
        .scan_light(&scan, &at("2026-12-03T17:00:00+01:00"))
        .is_empty());
    assert_eq!(
        s.scan_light(&scan, &at("2026-12-03T17:01:00+01:00")),
        [ScanWarning::GapTooLarge]
    );
    assert_eq!(
        s.scan_light(
            &at("2026-12-03T19:30:00+01:00"),
            &at("2026-12-03T20:00:00+01:00")
        ),
        [ScanWarning::DayNightChange]
    );
    assert_eq!(
        s.scan_light(&scan, &at("2026-12-03T23:00:00+01:00")),
        [ScanWarning::GapTooLarge, ScanWarning::DayNightChange]
    );
}

#[test]
fn day_window_uses_the_stored_offset_and_may_wrap() {
    let mut s = Settings::default();
    // 05:30 local at +01:00 is night although 04:30 UTC is too: same answer, other hour.
    let early = at("2026-12-03T05:30:00+01:00");
    let after = at("2026-12-03T06:10:00+01:00");

    assert_eq!(s.scan_light(&early, &after), [ScanWarning::DayNightChange]);

    s.day_start = time(22, 0, 0, 0);
    s.day_end = time(4, 0, 0, 0);

    assert!(s
        .scan_light(
            &at("2026-12-03T23:00:00+01:00"),
            &at("2026-12-04T01:00:00+01:00")
        )
        .is_empty());
}

#[test]
fn run_warnings_name_each_take_and_need_a_scan_time() {
    let mut fx = fixture();

    assert!(fx.sheet.scan_warnings(fx.runs[0]).unwrap().is_empty());

    fx.sheet.runs[0].scan.time = Some(at("2026-12-03T12:00:00+01:00"));
    let found = fx.sheet.scan_warnings(fx.runs[0]).unwrap();

    // Takes at 21:30: 9.5 h later and at night; 6 takes in run 1.
    assert_eq!(found.len(), 12);
    assert_eq!(ScanWarning::GapTooLarge.key(), "vfx.warn.scan_gap");
}

#[test]
fn keys_are_unique() {
    let mut keys = HashSet::new();
    let all = Optik::ALL
        .map(|v| v.key())
        .into_iter()
        .chain(Bewegung::ALL.map(|v| v.key()))
        .chain(OsmoProfil::ALL.map(|v| v.key()))
        .chain(OsmoObjektiv::ALL.map(|v| v.key()))
        .chain(FokusringArt::ALL.map(|v| v.key()))
        .chain(Traeger::ALL.map(|v| v.key()))
        .chain(VfxArt::ALL.map(|v| v.key()))
        .chain(Section::ALL.map(|v| v.key()))
        .chain([Profil::NLog.key(), Profil::Custom(String::new()).key()])
        .chain([
            ScanWarning::GapTooLarge.key(),
            ScanWarning::DayNightChange.key(),
        ]);
    let fx = fixture();
    let points = fx.sheet.points_of_run(fx.runs[0]).unwrap();
    let mut tripod = fx.sheet.clone();
    tripod.setups[0].movement = Some(Bewegung::Tripod);
    tripod.setups[0].ring.kind = Some(FokusringArt::Engraved);
    let more = tripod.points_of_run(fx.runs[0]).unwrap();
    let point_keys: HashSet<_> = points.iter().chain(&more).map(|p| p.key).collect();

    for key in all.chain(point_keys) {
        assert!(keys.insert(key), "duplicate key {key}");
    }
}
