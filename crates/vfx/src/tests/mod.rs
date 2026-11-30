//! Rules and exports through the public API.

use jiff::civil::date;
use uuid::Uuid;

use crate::*;

mod edit;
mod export;
mod keys;
mod rules;

const STAMP_A: &str = "2026-12-03T21:30:00+01:00";

fn at(text: &str) -> Stamp {
    text.parse().unwrap()
}

/// 1 day, 2 runs, 3 setups with 2 lenses, 8 takes (run 1: 3+3, run 2: 2).
struct Fx {
    sheet: Sheet,
    day: Uuid,
    runs: [Uuid; 2],
    setups: [Uuid; 3],
    lenses: [Uuid; 2],
}

fn fixture() -> Fx {
    let now = at(STAMP_A);
    let mut sheet = Sheet::new("Mythos Wartburg");
    let day = Day::new("DT05", date(2026, 12, 3), now);
    let run1 = Run::new(day.id, "Saal_Nacht", "Saal", now);
    let run2 = Run::new(day.id, "Saal_Tag", "Saal", now);

    let mut sirui = Lens::new("SIRUI 75 mm 1,33x", now);
    sirui.focal_mm = Some(75.0);
    sirui.optics = Some(Optik::Anamorphic133);
    sirui.ring.kind = Some(FokusringArt::Band);
    sirui.ring.carrier = Some(Traeger::Tape);
    sirui.ring.diameter_mm = Some(78.0);
    sirui.ring.stroke_mm = Some(0.5);
    let mut nikkor = Lens::new("Nikkor 35 mm", now);
    nikkor.focal_mm = Some(35.0);
    nikkor.optics = Some(Optik::Spherical);

    let setup_a = Setup::new(run1.id, "12", "4", now);
    let setup_b = Setup::new(run1.id, "12", "5", now);
    let setup_c = Setup::new(run2.id, "12", "4", now);
    let (days, lenses) = (vec![day.clone()], [sirui.id, nikkor.id]);
    let ids = (run1.id, run2.id, [setup_a.id, setup_b.id, setup_c.id]);

    sheet.days = days;
    sheet.runs = vec![run1, run2];
    sheet.setups = vec![setup_a, setup_b, setup_c];
    sheet.lenses = vec![sirui, nikkor];

    let mut fx = Fx {
        sheet,
        day: day.id,
        runs: [ids.0, ids.1],
        setups: ids.2,
        lenses,
    };
    fx.sheet
        .apply_lens(fx.setups[0], fx.lenses[0], now)
        .unwrap();
    fx.sheet
        .apply_lens(fx.setups[1], fx.lenses[1], now)
        .unwrap();
    fx.sheet
        .apply_lens(fx.setups[2], fx.lenses[0], now)
        .unwrap();
    for (setup, count) in [(0, 3), (1, 3), (2, 2)] {
        add_takes(&mut fx, setup, count);
    }

    fx
}

fn add_takes(fx: &mut Fx, setup: usize, count: usize) {
    let setup_id = fx.setups[setup];
    let mut take = Take::new(setup_id, 1, at(STAMP_A));
    take.hero_clip = Some("DSC_6529.MP4".to_string());
    take.osmo_clip = Some("CAM_20261203221500_0001_D.OSV".to_string());
    let mut last = take.id;
    fx.sheet.takes.push(take);
    for n in 1..count {
        let now = at(STAMP_A);
        last = fx.sheet.next_take(last, now).unwrap();
        assert_eq!(fx.sheet.take(last).unwrap().number, n as u32 + 1);
    }
}

/// The example of Lastenheft 6.1 as a sheet.
fn spec_sheet() -> (Sheet, Uuid) {
    let now = at("2026-12-03T22:30:00+01:00");
    let mut sheet = Sheet::new("Mythos Wartburg");
    let day = Day::new("DT05", date(2026, 12, 3), now);
    let mut run = Run::new(day.id, "Saal_Nacht", "Saal", now);
    run.scan.time = Some(at("2026-12-03T21:30:00+01:00"));
    run.scan.in_light = true;
    run.scan.pattern = true;
    run.hdri.position = Some("Tischmitte".to_string());
    run.hdri.height_cm = Some(120.0);
    run.hdri.iso = Some(100);
    run.hdri.white_balance_k = Some(3200);
    run.hdri.shutter_s = vec![0.0005, 0.002, 0.008, 0.033, 0.125, 0.5];
    run.hdri.first_file = Some("CAM_20261203220100_0001_D.JPG".to_string());
    run.hdri.last_file = Some("CAM_20261203220110_0006_D.JPG".to_string());

    let mut lens = Lens::new("SIRUI 75 mm 1,33x", now);
    lens.focal_mm = Some(75.0);
    lens.optics = Some(Optik::Anamorphic133);
    lens.ring = Ring {
        kind: Some(FokusringArt::Band),
        carrier: Some(Traeger::Tape),
        diameter_mm: Some(78.0),
        stroke_mm: Some(0.5),
    };

    let mut setup = Setup::new(run.id, "12", "4", now);
    setup.aperture = Some(2.8);
    setup.fps = Some(25.0);
    setup.shutter = Some("180°".to_string());
    setup.iso = Some(800);
    setup.white_balance_k = Some(3200);
    setup.hero_profile = Some(Profil::NLog);
    setup.movement = Some(Bewegung::Tripod);
    setup.height_cm = Some(142.0);
    setup.osmo_profile = Some(OsmoProfil::DLogM);
    setup.osmo_lens = Some(OsmoObjektiv::Back);

    let mut take = Take::new(setup.id, 3, now);
    take.hero_clip = Some("DSC_6531.MP4".to_string());
    take.osmo_clip = Some("CAM_20261203221500_0003_D.OSV".to_string());
    take.pattern_near = true;
    take.pattern_from_s = Some(0.0);
    take.pattern_to_s = Some(6.0);
    take.clap_audible = true;
    take.useful = true;
    take.vfx = vec![VfxTask {
        art: VfxArt::Ghost,
        from_frame: Some(450),
        to_frame: Some(603),
        text: "Hand durchscheinend".to_string(),
    }];
    let take_id = take.id;

    sheet.days = vec![day];
    sheet.runs = vec![run];
    sheet.setups = vec![setup];
    sheet.takes = vec![take];
    sheet.lenses = vec![lens];
    let (setup_id, lens_id) = (sheet.setups[0].id, sheet.lenses[0].id);
    sheet.apply_lens(setup_id, lens_id, now).unwrap();

    (sheet, take_id)
}
