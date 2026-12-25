//! The cards of a file, each a contact and its photo.

use alloc::string::String;
use alloc::vec::Vec;

use base64::Engine;

use super::labels::Labels;
use super::line::Line;
use super::unfold::Unfold;
use super::{Bound, Contact};

/// One card from a file: the contact and the photo it carried, if any.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take)]
pub struct Card {
    contact: Contact,
    photo: Option<Vec<u8>>,
}

/// What a file held.
#[derive(Debug, Default, losos_fields::Fields)]
#[fields(get, edit(cards), take(cards))]
pub struct Parsed {
    cards: Vec<Card>,
    /// Cards with nothing to call the contact by.
    skipped: usize,
}

impl Parsed {
    /// The cards in a file, in order.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Parsed {
        let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        let text = String::from_utf8_lossy(bytes);
        let mut out = Parsed::default();
        let mut lines: Vec<Line> = Vec::new();
        let mut depth = 0usize;
        for raw in Unfold::lines(&text) {
            let Some(line) = Line::read(&raw) else {
                continue;
            };
            if line.frames("BEGIN") {
                depth += 1;
                if depth == 1 {
                    lines.clear();
                }
            } else if line.frames("END") {
                if depth == 1 {
                    match Card::of(&lines) {
                        Some(card) => out.cards.push(card),
                        None => out.skipped += 1,
                    }
                }
                depth = depth.saturating_sub(1);
            } else if depth == 1 {
                // A card nested inside another (2.1's AGENT) is not a contact
                // of its own and not part of the outer one.
                lines.push(line);
            }
        }
        out
    }
}

impl Card {
    fn of(lines: &[Line]) -> Option<Card> {
        let labels = Labels::of(lines);
        let mut contact = Contact::default();
        let mut photo = None;
        for line in lines {
            match line.name().as_str() {
                "PHOTO" if photo.is_none() => photo = Self::photo_of(line),
                _ => contact.read(line, &labels),
            }
        }
        contact.tidy().then_some(Card { contact, photo })
    }

    /// The picture bytes of a `PHOTO` line: base64 inline (3.0's
    /// `ENCODING=b`, 2.1's `ENCODING=BASE64`) or a 4.0 `data:` URI. A photo
    /// by URL is left out: the box does not fetch what a file points at.
    fn photo_of(line: &Line) -> Option<Vec<u8>> {
        let raw = line.raw().trim();
        let encoded = if let Some(rest) = raw.strip_prefix("data:") {
            let (meta, data) = rest.split_once(',')?;
            if !meta.ends_with(";base64") || !meta.starts_with("image/") {
                return None;
            }
            data
        } else if line.param("ENCODING").is_some_and(|encoding| {
            encoding.eq_ignore_ascii_case("b") || encoding.eq_ignore_ascii_case("BASE64")
        }) {
            raw
        } else {
            return None;
        };
        let clean: String = encoded
            .chars()
            .filter(|letter| !letter.is_whitespace())
            .collect();
        if clean.len() > Bound::PhotoIn.size() / 3 * 4 + 4 {
            return None;
        }
        base64::engine::general_purpose::STANDARD_NO_PAD
            .decode(clean.trim_end_matches('='))
            .ok()
    }
}
