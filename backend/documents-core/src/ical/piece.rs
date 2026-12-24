//! A file of many events (an import, a subscribed feed) cut into one
//! calendar object per UID.

use super::calendar::Calendar;
use super::component::Component;
use super::line::Line;
use super::text::Text;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;
use sha1::{Digest, Sha1};

/// One calendar object cut out of a file: its UID and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub uid: String,
    pub text: String,
}

impl Piece {
    /// Every VEVENT and VTODO of a UID, with the VTIMEZONEs they name. One
    /// without a UID gets one made from its content, so the same file makes
    /// the same objects. `METHOD` is dropped: a stored object has none.
    #[must_use]
    pub fn split(text: &str, limit: usize) -> Vec<Piece> {
        let lines = Line::unfold(text);
        if !Component::is_calendar(&lines) {
            return Vec::new();
        }
        let (_, components) = Component::all(&lines);
        let zones: Vec<(String, &Component)> = components
            .iter()
            .filter(|component| component.name == "VTIMEZONE")
            .filter_map(|zone| Some((zone.first("TZID")?.value.trim().into(), zone)))
            .collect();
        let mut order: Vec<String> = Vec::new();
        let mut by_uid: BTreeMap<String, Vec<&Component>> = BTreeMap::new();
        for component in &components {
            if component.name != "VEVENT" && component.name != "VTODO" {
                continue;
            }
            let uid = Piece::uid_of(component);
            if !by_uid.contains_key(&uid) {
                if order.len() >= limit {
                    continue;
                }
                order.push(uid.clone());
            }
            by_uid.entry(uid).or_default().push(component);
        }
        order
            .into_iter()
            .map(|uid| Piece::of(&by_uid[&uid], uid, &zones))
            .collect()
    }

    /// The component's UID, or one made from its content.
    fn uid_of(component: &Component) -> String {
        component
            .first("UID")
            .map(|line| Text::bounded(&line.value, 255))
            .filter(|uid| !uid.is_empty())
            .unwrap_or_else(|| {
                let digest = Sha1::digest(component.lines.join("\n").as_bytes());
                let mut uid = String::new();
                for byte in digest.iter().take(12) {
                    let _ = write!(uid, "{byte:02x}");
                }
                uid.push_str("@losos");
                uid
            })
    }

    fn of(components: &[&Component], uid: String, zones: &[(String, &Component)]) -> Piece {
        let mut out = Calendar::opening();
        for (name, zone) in zones {
            if components
                .iter()
                .any(|component| component.names_zone(name))
            {
                out.extend(zone.lines.iter().cloned());
            }
        }
        let has_uid = components
            .iter()
            .any(|component| component.first("UID").is_some());
        for component in components {
            if has_uid {
                out.extend(component.lines.iter().cloned());
            } else {
                // The made-up UID goes in right after BEGIN.
                out.push(component.lines[0].clone());
                out.push(format!("UID:{uid}"));
                out.extend(component.lines[1..].iter().cloned());
            }
        }
        out.push("END:VCALENDAR".into());
        Piece {
            uid,
            text: Line::join(&out),
        }
    }
}

impl Component {
    /// Whether a line of it is in the zone called `name`.
    fn names_zone(&self, name: &str) -> bool {
        self.lines
            .iter()
            .any(|line| Line::parse(line).param("TZID") == Some(name))
    }
}
