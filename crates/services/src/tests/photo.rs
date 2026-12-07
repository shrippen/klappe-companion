//! Photos: resized, upright, with the EXIF the app writes (LF-79).

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder};
use klappe_datenblatt::MediaKind;

use super::*;
use crate::vfx::PhotoMeta;

/// A JPEG of `w` x `h`, with a TIFF block of `exif` in front if given.
fn jpeg(w: u32, h: u32, exif: Option<Vec<u8>>) -> Vec<u8> {
    let pixels: Vec<u8> = (0..w * h * 3).map(|i| (i % 251) as u8).collect();
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new(&mut out);
    if let Some(exif) = exif {
        encoder.set_exif_metadata(exif).unwrap();
    }
    encoder
        .write_image(&pixels, w, h, ExtendedColorType::Rgb8)
        .unwrap();

    out
}

/// A TIFF block that holds only the orientation.
fn orientation_only(value: u16) -> Vec<u8> {
    let mut tiff = vec![b'I', b'I', 42, 0, 8, 0, 0, 0, 1, 0];
    tiff.extend_from_slice(&0x0112u16.to_le_bytes());
    tiff.extend_from_slice(&3u16.to_le_bytes());
    tiff.extend_from_slice(&1u32.to_le_bytes());
    tiff.extend_from_slice(&value.to_le_bytes());
    tiff.extend_from_slice(&[0, 0, 0, 0, 0, 0]);

    tiff
}

fn meta(json: serde_json::Value) -> PhotoMeta {
    serde_json::from_value(json).unwrap()
}

/// Puts `bytes` into the outbox, prepares them and reads the result.
fn prepared(dir: &TempDir, bytes: &[u8], meta: &PhotoMeta) -> Vec<u8> {
    let session = open(dir);
    std::fs::create_dir_all(dir.path().join("out")).unwrap();
    std::fs::write(dir.path().join("out/p.jpg"), bytes).unwrap();
    session.photo_job("p.jpg", meta.clone()).run().unwrap();

    std::fs::read(dir.path().join("out/p.jpg")).unwrap()
}

fn size(bytes: &[u8]) -> (u32, u32) {
    image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .unwrap()
        .into_dimensions()
        .unwrap()
}

fn read_exif(bytes: &[u8]) -> exif::Exif {
    exif::Reader::new()
        .read_from_container(&mut Cursor::new(bytes))
        .unwrap()
}

fn text(exif: &exif::Exif, tag: exif::Tag, ifd: exif::In) -> String {
    let field = exif.get_field(tag, ifd).unwrap();

    field.display_value().to_string()
}

#[test]
fn a_big_photo_gets_a_long_side_of_2048() {
    let dir = TempDir::new().unwrap();

    let out = prepared(&dir, &jpeg(3000, 2000, None), &meta(json!({})));

    assert_eq!(size(&out), (2048, 1365));
}

#[test]
fn a_small_photo_keeps_its_size() {
    let dir = TempDir::new().unwrap();

    let out = prepared(&dir, &jpeg(640, 480, None), &meta(json!({})));

    assert_eq!(size(&out), (640, 480));
}

#[test]
fn the_exif_holds_device_date_and_orientation() {
    let dir = TempDir::new().unwrap();
    let info = meta(json!({ "make": "Google", "model": "Pixel 4" }));

    let exif = read_exif(&prepared(&dir, &jpeg(640, 480, None), &info));

    assert_eq!(
        text(&exif, exif::Tag::Make, exif::In::PRIMARY),
        "\"Google\""
    );
    assert_eq!(
        text(&exif, exif::Tag::Model, exif::In::PRIMARY),
        "\"Pixel 4\""
    );
    assert_eq!(
        exif.get_field(exif::Tag::Orientation, exif::In::PRIMARY)
            .unwrap()
            .value
            .get_uint(0),
        Some(1)
    );
    assert_eq!(
        text(&exif, exif::Tag::DateTimeOriginal, exif::In::PRIMARY),
        "2026-12-03 21:30:00"
    );
}

#[test]
fn a_fix_gives_gps_north_east_or_south_west() {
    let dir = TempDir::new().unwrap();

    let north = read_exif(&prepared(
        &dir,
        &jpeg(64, 48, None),
        &meta(json!({ "lat": 52.5, "lon": 13.25 })),
    ));
    let south = read_exif(&prepared(
        &dir,
        &jpeg(64, 48, None),
        &meta(json!({ "lat": -33.75, "lon": -70.5 })),
    ));

    let gps = |e: &exif::Exif, tag| text(e, tag, exif::In::PRIMARY);
    assert_eq!(gps(&north, exif::Tag::GPSLatitudeRef), "N");
    assert_eq!(gps(&north, exif::Tag::GPSLatitude), "52 deg 30 min 0 sec");
    assert_eq!(gps(&north, exif::Tag::GPSLongitudeRef), "E");
    assert_eq!(gps(&north, exif::Tag::GPSLongitude), "13 deg 15 min 0 sec");
    assert_eq!(gps(&south, exif::Tag::GPSLatitudeRef), "S");
    assert_eq!(gps(&south, exif::Tag::GPSLatitude), "33 deg 45 min 0 sec");
    assert_eq!(gps(&south, exif::Tag::GPSLongitudeRef), "W");
    assert_eq!(gps(&south, exif::Tag::GPSLongitude), "70 deg 30 min 0 sec");
}

#[test]
fn without_a_fix_there_is_no_gps() {
    let dir = TempDir::new().unwrap();

    let none = read_exif(&prepared(&dir, &jpeg(64, 48, None), &meta(json!({}))));
    let half = read_exif(&prepared(
        &dir,
        &jpeg(64, 48, None),
        &meta(json!({ "lat": 1.0 })),
    ));

    for exif in [none, half] {
        assert!(exif
            .get_field(exif::Tag::GPSLatitude, exif::In::PRIMARY)
            .is_none());
        assert!(exif
            .get_field(exif::Tag::GPSVersionID, exif::In::PRIMARY)
            .is_none());
    }
}

#[test]
fn a_turned_photo_is_made_upright() {
    let dir = TempDir::new().unwrap();
    // Stored 3000 x 2000 with orientation 6: shown as 2000 x 3000.
    let bytes = jpeg(3000, 2000, Some(orientation_only(6)));

    let out = prepared(&dir, &bytes, &meta(json!({})));

    assert_eq!(size(&out), (1365, 2048));
    assert_eq!(
        read_exif(&out)
            .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
            .unwrap()
            .value
            .get_uint(0),
        Some(1)
    );
}

#[test]
fn something_else_than_a_jpeg_is_refused_and_left_alone() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);
    std::fs::create_dir_all(dir.path().join("out")).unwrap();
    std::fs::write(dir.path().join("out/p.jpg"), b"not a picture").unwrap();

    let err = session
        .photo_job("p.jpg", meta(json!({})))
        .run()
        .unwrap_err();

    assert_eq!(err.key(), "ui.error.photo");
    assert_eq!(
        std::fs::read(dir.path().join("out/p.jpg")).unwrap(),
        b"not a picture"
    );
}

#[test]
fn a_prepared_photo_is_attached_whole() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    std::fs::write(dir.path().join("out/p.jpg"), jpeg(3000, 2000, None)).unwrap();

    session.photo_job("p.jpg", meta(json!({}))).run().unwrap();
    let id = session
        .attach_media(take, MediaKind::Photo, "p.jpg")
        .unwrap();

    let kept = std::fs::read(dir.path().join(format!("data/medien/{id}.jpg"))).unwrap();
    assert_eq!(size(&kept), (2048, 1365));
}

#[test]
fn a_photo_job_runs_on_another_thread_while_the_session_goes_on() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    std::fs::write(dir.path().join("out/p.jpg"), jpeg(3000, 2000, None)).unwrap();

    let job = session.photo_job("p.jpg", meta(json!({})));
    let worker = std::thread::spawn(move || job.run());
    // The session takes input meanwhile.
    set(&mut session, "take", take, "iso", json!(800));
    worker.join().unwrap().unwrap();

    let id = session
        .attach_media(take, MediaKind::Photo, "p.jpg")
        .unwrap();
    let kept = std::fs::read(dir.path().join(format!("data/medien/{id}.jpg"))).unwrap();
    assert_eq!(size(&kept), (2048, 1365));
}
