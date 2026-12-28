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
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Piece {
    uid: String,
    text: String,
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
        let zones = Zones::of(&components);
        let mut order: Vec<String> = Vec::new();
        let mut by_uid: BTreeMap<String, Vec<&Component>> = BTreeMap::new();
        for component in &components {
            if *component.name() != "VEVENT" && *component.name() != "VTODO" {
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
            .map(|line| Text::bounded(line.value(), 255))
            .filter(|uid| !uid.is_empty())
            .unwrap_or_else(|| {
                let digest = Sha1::digest(component.lines().join("\n").as_bytes());
                let mut uid = String::new();
                for byte in digest.iter().take(12) {
                    let _ = write!(uid, "{byte:02x}");
                }
                uid.push_str("@losos");
                uid
            })
    }

    fn of(components: &[&Component], uid: String, zones: &Zones) -> Piece {
        let mut out = Calendar::opening();
        for zone in zones.named_in(components) {
            out.extend(zone.lines().iter().cloned());
        }
        let has_uid = components
            .iter()
            .any(|component| component.first("UID").is_some());
        for component in components {
            if has_uid {
                out.extend(component.lines().iter().cloned());
            } else {
                // The made-up UID goes in right after BEGIN.
                out.push(component.lines()[0].clone());
                out.push(format!("UID:{uid}"));
                out.extend(component.lines()[1..].iter().cloned());
            }
        }
        out.push("END:VCALENDAR".into());
        Piece {
            uid,
            text: Line::join(&out),
        }
    }
}

/// A file's VTIMEZONEs by the name in their TZID, each with its place in
/// the file.
struct Zones<'a>(BTreeMap<String, Vec<(usize, &'a Component)>>);

impl<'a> Zones<'a> {
    fn of(components: &'a [Component]) -> Self {
        let mut by_name: BTreeMap<String, Vec<(usize, &Component)>> = BTreeMap::new();
        for (place, zone) in components.iter().enumerate() {
            if *zone.name() != "VTIMEZONE" {
                continue;
            }
            if let Some(line) = zone.first("TZID") {
                let name = line.value().trim().into();
                by_name.entry(name).or_default().push((place, zone));
            }
        }
        Zones(by_name)
    }

    /// The zones `components` name, in the file's order. Each line is read
    /// once, however many zones the file has.
    fn named_in(&self, components: &[&Component]) -> impl Iterator<Item = &'a Component> {
        let mut found: BTreeMap<usize, &'a Component> = BTreeMap::new();
        if !self.0.is_empty() {
            for line in components.iter().flat_map(|component| component.lines()) {
                let line = Line::parse(line);
                let zones = line.param("TZID").and_then(|name| self.0.get(name));
                found.extend(zones.into_iter().flatten().copied());
            }
        }
        found.into_values()
    }
}
