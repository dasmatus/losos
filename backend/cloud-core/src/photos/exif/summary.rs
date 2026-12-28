//! The few tags the photo views sort and group by: when the picture was
//! taken, the camera, the lens and where.

use super::{Reading, Wanted};
use alloc::format;
use alloc::string::{String, ToString};
use losos_convert::{Float, Whole};
use serde::{Deserialize, Serialize};

/// The parts of the tags the views use, worded for people.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(taken, camera, exposure, aperture, focal, lat, lon, width, height),
    take(exposure)
)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    /// As the camera's clock read it, `2019-06-08T10:12:31`, with no zone:
    /// cameras rarely know theirs.
    #[serde(skip_serializing_if = "Option::is_none")]
    taken: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    camera: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lens: Option<String>,
    /// `1/250 s`
    #[serde(skip_serializing_if = "Option::is_none")]
    exposure: Option<String>,
    /// `f/2.8`
    #[serde(skip_serializing_if = "Option::is_none")]
    aperture: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    iso: Option<u32>,
    /// `50 mm`
    #[serde(skip_serializing_if = "Option::is_none")]
    focal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lat: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lon: Option<f64>,
    /// Metres above sea level; below it is negative.
    #[serde(skip_serializing_if = "Option::is_none")]
    altitude: Option<f64>,
    /// The picture upright, in pixels.
    width: u32,
    height: u32,
}

impl Summary {
    /// The summary of a picture without tags: its size upright.
    #[must_use]
    pub fn sized(width: u32, height: u32) -> Self {
        Summary {
            width,
            height,
            ..Summary::default()
        }
    }

    /// Fill in what the picture's tags say, each read through `tag`.
    #[must_use]
    pub fn with(mut self, tag: &dyn Fn(Wanted) -> Option<Reading>) -> Self {
        let text = |wanted| tag(wanted).and_then(|reading| reading.text());
        let ratio = |wanted| tag(wanted).and_then(|reading| reading.ratio());
        let whole = |wanted| tag(wanted).and_then(|reading| reading.whole);
        self.taken = [
            Wanted::DateTimeOriginal,
            Wanted::DateTimeDigitized,
            Wanted::DateTime,
        ]
        .into_iter()
        .find_map(|wanted| text(wanted).as_deref().and_then(Self::iso_time));
        self.camera = Self::camera_name(text(Wanted::Make), text(Wanted::Model));
        self.lens = text(Wanted::LensModel).filter(|lens| !lens.is_empty());
        self.exposure = ratio(Wanted::ExposureTime).map(Self::exposure_time);
        self.aperture = ratio(Wanted::FNumber).map(|stop| format!("f/{}", Self::trim(stop)));
        self.iso = whole(Wanted::PhotographicSensitivity);
        self.focal = ratio(Wanted::FocalLength).map(|length| format!("{} mm", Self::trim(length)));
        let latitude = Self::coordinate(tag, Wanted::GpsLatitude, Wanted::GpsLatitudeRef, b'S');
        let longitude = Self::coordinate(tag, Wanted::GpsLongitude, Wanted::GpsLongitudeRef, b'W');
        if let (Some(latitude), Some(longitude)) = (latitude, longitude) {
            self.lat = Some(latitude);
            self.lon = Some(longitude);
        }
        self.altitude = ratio(Wanted::GpsAltitude).map(|height| {
            if whole(Wanted::GpsAltitudeRef) == Some(1) {
                -height
            } else {
                height
            }
        });
        self
    }

    fn exposure_time(seconds: f64) -> String {
        if seconds > 0.0 && seconds < 1.0 {
            // A fraction of two 32-bit numbers, so its inverse is below
            // 2^32 and the rounding, half up, is exact.
            let inverse = 1.0 / seconds;
            let down = inverse.whole();
            let nearest = down + i64::from(inverse - down.float() >= 0.5);
            format!("1/{nearest} s")
        } else {
            format!("{} s", Self::trim(seconds))
        }
    }

    /// Degrees, minutes and seconds with their hemisphere, as one signed
    /// number.
    fn coordinate(
        tag: &dyn Fn(Wanted) -> Option<Reading>,
        value: Wanted,
        reference: Wanted,
        negative: u8,
    ) -> Option<f64> {
        let degrees = tag(value)?.degrees()?;
        let south_or_west = tag(reference)?.starts_with(negative);
        let degrees = if south_or_west { -degrees } else { degrees };
        (degrees.is_finite() && degrees.abs() <= 180.0).then_some(degrees)
    }

    /// `2019:06:08 10:12:31` as `2019-06-08T10:12:31`, or nothing for a
    /// clock that was never set.
    pub(super) fn iso_time(clock: &str) -> Option<String> {
        let bytes = clock.trim().as_bytes();
        if bytes.len() < 19
            || !bytes[..19].iter().enumerate().all(|(i, byte)| match i {
                4 | 7 => *byte == b':' || *byte == b'-',
                10 => *byte == b' ' || *byte == b'T',
                13 | 16 => *byte == b':',
                _ => byte.is_ascii_digit(),
            })
        {
            return None;
        }
        let clock = &clock.trim()[..19];
        if clock.starts_with("0000") {
            return None;
        }
        Some(format!(
            "{}-{}-{}T{}",
            &clock[0..4],
            &clock[5..7],
            &clock[8..10],
            &clock[11..19]
        ))
    }

    /// "Canon" and "Canon EOS R6" are one camera, not "Canon Canon EOS R6".
    pub(super) fn camera_name(make: Option<String>, model: Option<String>) -> Option<String> {
        match (make, model) {
            (Some(make), Some(model)) => {
                let first = make.split_whitespace().next().unwrap_or("").to_lowercase();
                if !first.is_empty() && model.to_lowercase().starts_with(&first) {
                    Some(model)
                } else {
                    Some(format!("{make} {model}"))
                }
            }
            (Some(one), None) | (None, Some(one)) => Some(one),
            (None, None) => None,
        }
    }

    fn trim(value: f64) -> String {
        let text = format!("{value:.1}");
        text.strip_suffix(".0").map(str::to_string).unwrap_or(text)
    }
}
