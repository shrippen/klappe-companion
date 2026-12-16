use klappe_unterwegs::{DeviceId, Stamp};

use super::*;
use crate::templates::Exposure;

fn now(secs: i64, device: u32) -> Now {
    Now {
        stamp: Stamp::new(
            jiff::Timestamp::from_second(secs).unwrap(),
            jiff::tz::Offset::UTC,
        ),
        mark: Mark::new(secs, 0, DeviceId::new(device)),
    }
}

fn frame(name: &str, width: f64, height: f64) -> FrameSpec {
    FrameSpec {
        name: name.into(),
        width,
        height,
    }
}

fn names(m: &Material) -> Vec<&str> {
    m.living::<FrameSpec>()
        .iter()
        .map(|f| f.spec.v.name.as_str())
        .collect()
}

fn full() -> Material {
    let mut m = Material::default();
    let lut = LutSpec {
        name: "Show".into(),
        input: LutInput::AcesCct,
    };
    m.add_lut(Uuid::from_u128(1), lut, 33, now(1, 1)).unwrap();
    m.add(frame("Kino", 2.39, 1.0), now(2, 1)).unwrap();
    let band = Band {
        from: 0.38,
        to: 0.42,
        color: Exposure::Green,
    };
    let bands = vec![band];
    m.add(
        FalseColor {
            name: "Haut".into(),
            bands,
        },
        now(3, 1),
    )
    .unwrap();
    let target = ScopeTarget {
        name: "Wand".into(),
        cb: -0.2,
        cr: -0.3,
    };
    m.add(target, now(4, 1)).unwrap();

    m
}

#[test]
fn the_file_reads_back() {
    let m = full();
    let yaml = device_yaml(&m).unwrap();
    for word in [
        "schema: 1",
        "size: 33",
        "input: acescct",
        "color: green",
        "width: 2.39",
    ] {
        assert!(yaml.contains(word), "{word} in:\n{yaml}");
    }
    assert_eq!(read_device(&yaml).unwrap(), m);
    assert_eq!(m.high(), now(4, 1).mark);
}

// Two phones change and delete apart from each other; the later of each holds, in any order.
#[test]
fn two_phones_agree() {
    let mut a = Material::default();
    let kept = a.add(frame("eins", 2.0, 1.0), now(1, 1)).unwrap();
    let gone = a.add(frame("zwei", 1.85, 1.0), now(2, 1)).unwrap();
    let mut b = a.clone();

    a.change(kept, frame("A", 2.0, 1.0), now(5, 1)).unwrap();
    b.change(kept, frame("B", 1.5, 1.0), now(6, 2)).unwrap();
    b.delete::<FrameSpec>(gone, now(7, 2)).unwrap();

    let both = merge(&[a.clone(), b.clone()]);
    assert_eq!(names(&both), ["B"]);
    assert_eq!(merge(&[b, a.clone(), a]), both);
    assert_eq!(merge(&[both.clone(), both.clone()]), both);
}

#[test]
fn nothing_out_of_bounds_is_added_or_set() {
    let mut m = Material::default();
    assert!(m.add(frame("", 20.0, 1.0), now(1, 1)).is_err());
    assert!(m.add(frame("", 0.0, 1.0), now(1, 1)).is_err());
    assert!(m.add(frame("", f64::NAN, 1.0), now(1, 1)).is_err());
    let far = ScopeTarget {
        name: String::new(),
        cb: 0.6,
        cr: 0.0,
    };
    assert!(m.add(far, now(1, 1)).is_err());
    let band = |from, to| Band {
        from,
        to,
        color: Exposure::Red,
    };
    let template = |bands| FalseColor {
        name: String::new(),
        bands,
    };
    assert!(m
        .add(template(vec![band(0.5, 0.7), band(0.2, 0.6)]), now(1, 1))
        .is_err());
    assert!(m.add(template(vec![band(0.5, 0.5)]), now(1, 1)).is_err());
    assert_eq!(m, Material::default());

    m.add(template(vec![band(0.6, 0.7), band(0.2, 0.6)]), now(1, 1))
        .unwrap();
    let id = m.add(frame("gut", 2.0, 1.0), now(1, 1)).unwrap();
    assert!(m.change(id, frame("", 0.1, 1.0), now(2, 1)).is_err());
    assert_eq!(names(&m), ["gut"]);
}

// FORMAT.md: such an entry is skipped, the others and the file hold.
#[test]
fn an_entry_that_cannot_be_shown_is_skipped() {
    let yaml = device_yaml(&full()).unwrap();
    for (from, to) in [
        ("input: acescct", "input: logc9"),
        ("size: 33", "size: 99"),
        ("color: green", "color: mauve"),
        ("width: 2.39", "width: 239.0"),
        ("cb: -0.2", "cb: -2"),
    ] {
        assert!(yaml.contains(from), "{from}");
        let m = read_device(&yaml.replace(from, to)).unwrap();
        let left = m.luts.len() + m.frames.len() + m.false_colors.len() + m.scope_targets.len();
        assert_eq!(left, 3, "{to}");
    }
}

#[test]
fn a_file_that_must_stay_is_refused() {
    let yaml = device_yaml(&full()).unwrap();
    let newer = yaml.replace("schema: 1", "schema: 2");
    assert!(matches!(
        read_device(&newer),
        Err(MaterialError::SchemaTooNew { found: 2 })
    ));
    let torn = format!("{yaml}<<<<<<< HEAD\n");
    assert!(matches!(
        read_device(&torn),
        Err(MaterialError::Conflict { .. })
    ));
    assert!(matches!(
        read_device("luts: []"),
        Err(MaterialError::NoSchema)
    ));
}
