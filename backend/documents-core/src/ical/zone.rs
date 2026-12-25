//! How a time is meant: a day, a moment, or a wall clock somewhere.

use alloc::borrow::ToOwned;
use alloc::string::String;

/// How a time is meant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Zone {
    /// A whole day, `VALUE=DATE`.
    Date,
    /// A wall clock wherever the reader is.
    Floating,
    /// A moment, written with `Z`.
    Utc,
    /// A wall clock in a named zone (`TZID=`).
    Tz(String),
}

impl Zone {
    /// A zone name the page may hand in: IANA-shaped, nothing that could
    /// break a parameter.
    pub(super) fn is_name(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= 64
            && name
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || "/_-+".contains(letter))
    }

    /// A TZID as a zone. Outlook and older exporters write their own names
    /// or a path prefix; the common ones are turned into IANA names, and
    /// anything else is kept for the page to try.
    pub(super) fn of_tzid(tzid: &str) -> Zone {
        let name = tzid.trim().trim_start_matches('/');
        // "/mozilla.org/20050126_1/Europe/Bratislava" and the like.
        let name = match name.find(|letter: char| letter.is_ascii_uppercase()) {
            Some(at) if name[..at].contains('/') => &name[at..],
            _ => name,
        };
        let mapped = match name {
            "UTC" | "GMT" | "Z" | "Etc/UTC" | "Etc/GMT" | "Coordinated Universal Time" => {
                return Zone::Utc
            }
            "Central Europe Standard Time" => "Europe/Budapest",
            "Central European Standard Time" => "Europe/Warsaw",
            "W. Europe Standard Time" => "Europe/Berlin",
            "Romance Standard Time" => "Europe/Paris",
            "GMT Standard Time" => "Europe/London",
            "E. Europe Standard Time" => "Europe/Chisinau",
            "FLE Standard Time" => "Europe/Kyiv",
            "Eastern Standard Time" => "America/New_York",
            "Central Standard Time" => "America/Chicago",
            "Mountain Standard Time" => "America/Denver",
            "Pacific Standard Time" => "America/Los_Angeles",
            other => other,
        };
        if Zone::is_name(mapped) {
            Zone::Tz(mapped.to_owned())
        } else {
            Zone::Floating
        }
    }
}
