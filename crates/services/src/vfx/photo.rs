//! A photo from the camera (or picked on the desktop) made ready to keep: at most 2048 px on its
//! long side, upright, JPEG, with the EXIF the app writes itself. The platform's own file has
//! none (its camera backend writes no EXIF), so the date, the device and the GPS fix come here.
//!
//! ```text
//! outbox file ──decode──► upright pixels ──resize──► JPEG + EXIF ──► the same outbox file
//! ```

use std::io::Cursor;

use image::codecs::jpeg::{JpegDecoder, JpegEncoder};
use image::{DynamicImage, ImageDecoder, ImageEncoder};
use serde::Deserialize;

use super::exif::{self, Exif, Fix};
use crate::error::ServiceError;
use crate::session::Session;

/// The long side of a kept photo, in pixels.
pub(crate) const PHOTO_LONG_SIDE: u32 = 2048;
const JPEG_QUALITY: u8 = 85;

/// What the platform knows about a photo: the device and, if it has one, a position.
#[derive(Debug, Default, Deserialize)]
pub struct PhotoMeta {
    make: Option<String>,
    model: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
}

impl PhotoMeta {
    fn fix(&self) -> Option<Fix> {
        Some(Fix {
            lat: self.lat?,
            lon: self.lon?,
        })
    }
}

fn bad(text: impl ToString) -> ServiceError {
    ServiceError::Photo(text.to_string())
}

/// `bytes` of a JPEG as a JPEG of at most `PHOTO_LONG_SIDE`, upright, with the block `exif`.
pub(crate) fn prepare(bytes: &[u8], exif: &Exif) -> Result<Vec<u8>, ServiceError> {
    let mut decoder = JpegDecoder::new(Cursor::new(bytes)).map_err(bad)?;
    let orientation = decoder.orientation().map_err(bad)?;
    let mut picture = DynamicImage::from_decoder(decoder).map_err(bad)?;
    picture.apply_orientation(orientation);

    if picture.width().max(picture.height()) > PHOTO_LONG_SIDE {
        // A box filter: Lanczos needs an f32 copy of the 12 MP picture, which a phone without
        // spare memory does not survive (the Pixel 4 was killed by the system).
        picture = picture.thumbnail(PHOTO_LONG_SIDE, PHOTO_LONG_SIDE);
    }

    let (width, height) = (picture.width(), picture.height());
    let pixels = picture.into_rgb8();
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
    encoder.set_exif_metadata(exif::build(exif)).map_err(bad)?;
    encoder
        .write_image(
            pixels.as_raw(),
            width,
            height,
            image::ExtendedColorType::Rgb8,
        )
        .map_err(bad)?;

    Ok(out)
}

impl Session {
    /// Makes the photo `outbox_file` ready: resized, upright, with EXIF; written back into the
    /// outbox under the same name, so `attach_media` takes it as it is.
    pub fn prepare_photo(&self, outbox_file: &str, meta: &PhotoMeta) -> Result<(), ServiceError> {
        let bytes = self.store().read_outbox(outbox_file)?;
        let at = self.now().local();
        let date_time = format!(
            "{:04}:{:02}:{:02} {:02}:{:02}:{:02}",
            at.year(),
            at.month(),
            at.day(),
            at.hour(),
            at.minute(),
            at.second()
        );

        let exif = Exif {
            make: meta.make.as_deref(),
            model: meta.model.as_deref(),
            date_time: &date_time,
            fix: meta.fix(),
        };
        let ready = prepare(&bytes, &exif)?;

        Ok(self.store().replace_outbox(outbox_file, &ready)?)
    }
}
