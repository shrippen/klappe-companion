//! The small EXIF block of a photo, written by hand: make, model, orientation, date and time,
//! and GPS if there is a fix. Little-endian TIFF inside, as `image` wants it for a JPEG.
//!
//! ```text
//! TIFF header (8)
//! IFD0      Make, Model, Orientation, ->Exif IFD, ->GPS IFD     (entry table, then its data)
//! Exif IFD  DateTimeOriginal
//! GPS IFD   Version, LatRef, Lat, LonRef, Lon
//! ```

const HEADER: [u8; 8] = [b'I', b'I', 42, 0, 8, 0, 0, 0];
const ENTRY_LEN: usize = 12;
const INLINE_LEN: usize = 4;

const TYPE_BYTE: u16 = 1;
const TYPE_ASCII: u16 = 2;
const TYPE_SHORT: u16 = 3;
const TYPE_LONG: u16 = 4;
const TYPE_RATIONAL: u16 = 5;

const TAG_MAKE: u16 = 0x010f;
const TAG_MODEL: u16 = 0x0110;
const TAG_ORIENTATION: u16 = 0x0112;
const TAG_EXIF_IFD: u16 = 0x8769;
const TAG_GPS_IFD: u16 = 0x8825;
const TAG_DATE_ORIGINAL: u16 = 0x9003;
const TAG_GPS_VERSION: u16 = 0x0000;
const TAG_GPS_LAT_REF: u16 = 0x0001;
const TAG_GPS_LAT: u16 = 0x0002;
const TAG_GPS_LON_REF: u16 = 0x0003;
const TAG_GPS_LON: u16 = 0x0004;

const ORIENTATION_UPRIGHT: u16 = 1;
const GPS_VERSION: [u8; 4] = [2, 3, 0, 0];
/// Seconds of arc are kept to 1/10000.
const SECONDS_DENOMINATOR: u32 = 10_000;
const MINUTES_PER_DEGREE: f64 = 60.0;

/// A position in degrees, south and west negative.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Fix {
    pub lat: f64,
    pub lon: f64,
}

/// What goes into the block. `date_time` is `YYYY:MM:DD HH:MM:SS`.
#[derive(Debug)]
pub(crate) struct Exif<'a> {
    pub make: Option<&'a str>,
    pub model: Option<&'a str>,
    pub date_time: &'a str,
    pub fix: Option<Fix>,
}

struct Entry {
    tag: u16,
    kind: u16,
    count: u32,
    value: Vec<u8>,
}

fn ascii(tag: u16, text: &str) -> Entry {
    let mut value = text.as_bytes().to_vec();
    value.push(0);

    Entry {
        tag,
        kind: TYPE_ASCII,
        count: value.len() as u32,
        value,
    }
}

fn long(tag: u16, number: u32) -> Entry {
    Entry {
        tag,
        kind: TYPE_LONG,
        count: 1,
        value: number.to_le_bytes().to_vec(),
    }
}

/// Degrees, minutes, seconds of an absolute angle as three rationals.
fn dms(angle: f64) -> Vec<u8> {
    let angle = angle.abs();
    let degrees = angle.trunc();
    let minutes_all = (angle - degrees) * MINUTES_PER_DEGREE;
    let minutes = minutes_all.trunc();
    let seconds = (minutes_all - minutes) * MINUTES_PER_DEGREE;
    let scaled = (seconds * f64::from(SECONDS_DENOMINATOR)).round() as u32;

    let mut bytes = Vec::new();
    for (num, den) in [
        (degrees as u32, 1),
        (minutes as u32, 1),
        (scaled, SECONDS_DENOMINATOR),
    ] {
        bytes.extend_from_slice(&num.to_le_bytes());
        bytes.extend_from_slice(&den.to_le_bytes());
    }
    bytes
}

fn gps_entries(fix: Fix) -> Vec<Entry> {
    let axis = |ref_tag, tag, angle: f64, plus, minus| {
        let side = if angle < 0.0 { minus } else { plus };
        [
            ascii(ref_tag, side),
            Entry {
                tag,
                kind: TYPE_RATIONAL,
                count: 3,
                value: dms(angle),
            },
        ]
    };

    let mut entries = vec![Entry {
        tag: TAG_GPS_VERSION,
        kind: TYPE_BYTE,
        count: 4,
        value: GPS_VERSION.to_vec(),
    }];
    entries.extend(axis(TAG_GPS_LAT_REF, TAG_GPS_LAT, fix.lat, "N", "S"));
    entries.extend(axis(TAG_GPS_LON_REF, TAG_GPS_LON, fix.lon, "E", "W"));
    entries
}

/// One IFD placed at `at` (offset from the TIFF start): the count, the sorted entries, the
/// end of the chain, then the values that do not fit into an entry.
fn ifd(entries: &[Entry], at: u32) -> Vec<u8> {
    let table = 2 + entries.len() * ENTRY_LEN + 4;
    let mut head = (entries.len() as u16).to_le_bytes().to_vec();
    let mut data = Vec::new();

    for entry in entries {
        head.extend_from_slice(&entry.tag.to_le_bytes());
        head.extend_from_slice(&entry.kind.to_le_bytes());
        head.extend_from_slice(&entry.count.to_le_bytes());
        if entry.value.len() <= INLINE_LEN {
            let mut inline = entry.value.clone();
            inline.resize(INLINE_LEN, 0);
            head.extend_from_slice(&inline);
            continue;
        }

        let offset = at + (table + data.len()) as u32;
        head.extend_from_slice(&offset.to_le_bytes());
        data.extend_from_slice(&entry.value);
        // Values start on an even offset.
        if data.len() % 2 == 1 {
            data.push(0);
        }
    }

    head.extend_from_slice(&0u32.to_le_bytes());
    head.extend(data);
    head
}

/// The TIFF bytes of the block (the JPEG writer adds the `Exif` marker).
pub(crate) fn build(exif: &Exif) -> Vec<u8> {
    let mut root = Vec::new();
    if let Some(make) = exif.make {
        root.push(ascii(TAG_MAKE, make));
    }
    if let Some(model) = exif.model {
        root.push(ascii(TAG_MODEL, model));
    }
    root.push(Entry {
        tag: TAG_ORIENTATION,
        kind: TYPE_SHORT,
        count: 1,
        value: ORIENTATION_UPRIGHT.to_le_bytes().to_vec(),
    });
    root.push(long(TAG_EXIF_IFD, 0));
    if exif.fix.is_some() {
        root.push(long(TAG_GPS_IFD, 0));
    }

    let inner = [ascii(TAG_DATE_ORIGINAL, exif.date_time)];
    let gps = exif.fix.map(gps_entries);

    // The pointers hold where the next IFD starts, which only the sizes before it decide.
    let exif_at = HEADER.len() as u32 + ifd(&root, 0).len() as u32;
    let gps_at = exif_at + ifd(&inner, 0).len() as u32;
    for entry in &mut root {
        match entry.tag {
            TAG_EXIF_IFD => entry.value = exif_at.to_le_bytes().to_vec(),
            TAG_GPS_IFD => entry.value = gps_at.to_le_bytes().to_vec(),
            _ => {}
        }
    }
    root.sort_by_key(|e| e.tag);

    let mut tiff = HEADER.to_vec();
    tiff.extend(ifd(&root, HEADER.len() as u32));
    tiff.extend(ifd(&inner, exif_at));
    if let Some(gps) = gps {
        tiff.extend(ifd(&gps, gps_at));
    }
    tiff
}
