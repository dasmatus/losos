//! What a camera wrote about a picture, worded for people: the summary the
//! photo views sort and group by, and the list of every tag. The caller
//! parses the EXIF block and hands its tags over as [`Reading`]s.

mod field;
mod summary;
#[cfg(test)]
mod tests;

pub use field::{Block, Field};
pub use summary::Summary;

use alloc::string::String;
use alloc::vec::Vec;

/// The tags the summary is made from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    DateTimeOriginal,
    DateTimeDigitized,
    DateTime,
    Make,
    Model,
    LensModel,
    ExposureTime,
    FNumber,
    PhotographicSensitivity,
    FocalLength,
    GpsLatitude,
    GpsLatitudeRef,
    GpsLongitude,
    GpsLongitudeRef,
    GpsAltitude,
    GpsAltitudeRef,
}

/// A tag's value by its type.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Ascii(Vec<Vec<u8>>),
    /// Each fraction as a number, `None` for one over zero.
    Ratios(Vec<Option<f64>>),
    /// The same, of a type that can be negative.
    SignedRatios(Vec<Option<f64>>),
    Other,
}

/// One tag as the reader found it.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(build)]
pub struct Reading {
    kind: Kind,
    /// The value as the reader words it, without its unit.
    shown: String,
    /// The first number of a value that is whole and unsigned.
    whole: Option<u32>,
}

impl Reading {
    fn text(&self) -> Option<String> {
        let Kind::Ascii(parts) = &self.kind else {
            return Some(self.shown.clone());
        };
        let said: Vec<String> = parts
            .iter()
            .map(|part| {
                String::from_utf8_lossy(part)
                    .trim_matches(char::from(0))
                    .trim()
                    .into()
            })
            .filter(|part: &String| !part.is_empty())
            .collect();
        (!said.is_empty()).then(|| said.join(" "))
    }

    fn ratio(&self) -> Option<f64> {
        match &self.kind {
            Kind::Ratios(parts) | Kind::SignedRatios(parts) => parts.first().copied().flatten(),
            Kind::Ascii(_) | Kind::Other => None,
        }
        .filter(|value| value.is_finite())
    }

    /// Degrees, minutes and seconds as one number.
    fn degrees(&self) -> Option<f64> {
        let Kind::Ratios(parts) = &self.kind else {
            return None;
        };
        let parts = parts.iter().copied().collect::<Option<Vec<f64>>>()?;
        let [degrees, minutes, seconds, ..] = parts[..] else {
            return None;
        };
        Some(degrees + minutes / 60.0 + seconds / 3600.0)
    }

    fn starts_with(&self, letter: u8) -> bool {
        match &self.kind {
            Kind::Ascii(parts) => parts.first().and_then(|part| part.first()) == Some(&letter),
            _ => false,
        }
    }
}
