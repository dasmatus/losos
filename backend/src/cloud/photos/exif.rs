//! A picture's EXIF block, parsed and handed to the rules in
//! `losos_cloud_core::photos::exif`: the few tags the photo views sort and
//! group by, and the list of every tag.
//!
//! The block comes from the image decoder ([`crate::cloud::preview::open_upright`]),
//! so a picture is opened once for its tags, its size and its faces.

use exif::{Context, Exif, In, Tag, Value};
use losos_cloud_core::photos::exif::{Block, Kind, Reading, Wanted};
pub use losos_cloud_core::photos::exif::{Field, Summary};

/// A picture's parsed tags.
struct Tags(Exif);

/// A picture's summary and every tag, from its raw EXIF block (none for a
/// picture without one) and its size upright.
pub fn read(raw: Option<&[u8]>, width: u32, height: u32) -> (Summary, Vec<Field>) {
    let summary = Summary::sized(width, height);
    let Some(tags) = raw.and_then(Tags::parse) else {
        return (summary, Vec::new());
    };
    (summary.with(&|wanted| tags.reading(wanted)), tags.fields())
}

impl Tags {
    fn parse(raw: &[u8]) -> Option<Self> {
        // JPEG's APP1 starts with this; the TIFF data follows.
        let raw = raw.strip_prefix(b"Exif\0\0").unwrap_or(raw);
        exif::Reader::new().read_raw(raw.to_vec()).ok().map(Tags)
    }

    /// The reader's name for a tag the summary asks for.
    fn tag(wanted: Wanted) -> Tag {
        match wanted {
            Wanted::DateTimeOriginal => Tag::DateTimeOriginal,
            Wanted::DateTimeDigitized => Tag::DateTimeDigitized,
            Wanted::DateTime => Tag::DateTime,
            Wanted::Make => Tag::Make,
            Wanted::Model => Tag::Model,
            Wanted::LensModel => Tag::LensModel,
            Wanted::ExposureTime => Tag::ExposureTime,
            Wanted::FNumber => Tag::FNumber,
            Wanted::PhotographicSensitivity => Tag::PhotographicSensitivity,
            Wanted::FocalLength => Tag::FocalLength,
            Wanted::GpsLatitude => Tag::GPSLatitude,
            Wanted::GpsLatitudeRef => Tag::GPSLatitudeRef,
            Wanted::GpsLongitude => Tag::GPSLongitude,
            Wanted::GpsLongitudeRef => Tag::GPSLongitudeRef,
            Wanted::GpsAltitude => Tag::GPSAltitude,
            Wanted::GpsAltitudeRef => Tag::GPSAltitudeRef,
        }
    }

    fn reading(&self, wanted: Wanted) -> Option<Reading> {
        let field = self.0.get_field(Self::tag(wanted), In::PRIMARY)?;
        let kind = match &field.value {
            Value::Ascii(parts) => Kind::Ascii(parts.clone()),
            Value::Rational(parts) => Kind::Ratios(
                parts
                    .iter()
                    .map(|part| (part.denom != 0).then(|| part.to_f64()))
                    .collect(),
            ),
            Value::SRational(parts) => Kind::SignedRatios(
                parts
                    .iter()
                    .map(|part| (part.denom != 0).then(|| part.to_f64()))
                    .collect(),
            ),
            _ => Kind::Other,
        };
        Some(
            Reading::build()
                .kind(kind)
                .shown(field.display_value().to_string())
                .whole(field.value.get_uint(0))
                .done(),
        )
    }

    fn fields(&self) -> Vec<Field> {
        self.0
            .fields()
            .filter(|field| field.ifd_num == In::PRIMARY)
            .filter_map(|field| {
                let name = field.tag.to_string();
                let binary = match &field.value {
                    Value::Undefined(bytes, _) => Some(bytes.len()),
                    _ => None,
                };
                if !Field::listed(&name, binary) {
                    return None;
                }
                let block = match field.tag.context() {
                    Context::Gps => Block::Gps,
                    Context::Tiff => Block::Tiff,
                    Context::Exif => Block::Exif,
                    _ => Block::Other,
                };
                let shown = field.display_value().with_unit(&self.0).to_string();
                Field::new(block, name, &shown)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
