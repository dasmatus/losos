//! One content line of a card.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::quoted_printable::QuotedPrintable;
use super::text::Text;
use super::Contact;

/// One content line: `group.NAME;PARAM=a,b;BARE:value`.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(group, name, raw))]
pub(super) struct Line {
    group: String,
    name: String,
    /// Parameters, names upper case, values as written.
    params: Vec<(String, String)>,
    /// The value, still escaped, already quoted-printable decoded.
    raw: String,
}

impl Line {
    pub(super) fn read(line: &str) -> Option<Line> {
        let at = Self::colon(line)?;
        let (head, value) = (&line[..at], &line[at + 1..]);
        let mut parts = Text::new(head).split_unquoted(';').into_iter();
        let full = parts.next()?.trim();
        let (group, name) = full.rsplit_once('.').unwrap_or(("", full));
        if name.is_empty() {
            return None;
        }
        let mut line = Line {
            group: group.to_string(),
            name: name.to_ascii_uppercase(),
            params: parts.map(Self::parameter).collect(),
            raw: value.to_string(),
        };
        if line.is_quoted_printable() {
            line.raw = QuotedPrintable::new(&line.raw).text(line.param("CHARSET"));
        }
        Some(line)
    }

    /// The colon that ends the name: the first one outside quotes.
    fn colon(line: &str) -> Option<usize> {
        let mut quoted = false;
        line.char_indices().find_map(|(i, letter)| {
            quoted ^= letter == '"';
            (letter == ':' && !quoted).then_some(i)
        })
    }

    fn parameter(part: &str) -> (String, String) {
        if let Some((key, value)) = part.split_once('=') {
            return (
                key.trim().to_ascii_uppercase(),
                value.trim().trim_matches('"').to_string(),
            );
        }
        // 2.1: a bare parameter is a TYPE, or an ENCODING.
        let bare = part.trim().to_ascii_uppercase();
        let key = match bare.as_str() {
            "QUOTED-PRINTABLE" | "BASE64" => "ENCODING",
            _ => "TYPE",
        };
        (key.to_string(), bare)
    }

    pub(super) fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub(super) fn is_quoted_printable(&self) -> bool {
        self.param("ENCODING")
            .is_some_and(|encoding| encoding.eq_ignore_ascii_case("QUOTED-PRINTABLE"))
    }

    /// Whether the line is `name:VCARD`, a card's frame.
    pub(super) fn frames(&self, name: &str) -> bool {
        self.name == name && self.raw.trim().eq_ignore_ascii_case("VCARD")
    }

    /// Every TYPE value, lower case, `TYPE=a,b` and repeated `TYPE`s alike.
    pub(super) fn types(&self) -> Vec<String> {
        self.params
            .iter()
            .filter(|(key, _)| key == "TYPE")
            .flat_map(|(_, value)| value.split(','))
            .map(|kind| kind.trim().trim_matches('"').to_ascii_lowercase())
            .filter(|kind| !kind.is_empty())
            .collect()
    }

    pub(super) fn text(&self) -> String {
        Text::new(&self.raw).unescape()
    }

    /// The value's parts, split on `at` and unescaped.
    pub(super) fn parts(&self, at: char) -> Vec<String> {
        Text::new(&self.raw)
            .split_escaped(at)
            .iter()
            .map(|part| Text::new(part).unescape())
            .collect()
    }

    /// Whether a card's reading takes this line into a [`Contact`] (or the
    /// card's frame), so that a rewrite writes it anew, not keeps it.
    pub(super) fn is_read(&self) -> bool {
        match self.name.as_str() {
            "BEGIN" | "END" | "VERSION" | "PRODID" | "REV" | "KIND" | "FN" | "N" | "NICKNAME"
            | "ORG" | "TITLE" | "EMAIL" | "TEL" | "ADR" | "LABEL" | "URL" | "CATEGORIES"
            | "X-LOSOS-MESH" | "BDAY" | "NOTE" | "UID" | "PHOTO" => true,
            "IMPP" | "X-MATRIX" => Contact::matrix_from_uri(&self.text()).is_some(),
            _ => false,
        }
    }
}
