//! Keys on the cards in LosOS Contacts.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use base64::{engine::general_purpose::STANDARD, Engine as _};

use super::Percent;

/// One property of a vCard: `item1.KEY;ENCODING=b:value`.
struct Property<'card> {
    /// Without its group, upper case.
    name: String,
    params: String,
    value: &'card str,
}

impl<'card> Property<'card> {
    fn read(line: &'card str) -> Option<Property<'card>> {
        let (head, value) = line.split_once(':')?;
        let mut parts = head.split(';');
        let name = parts.next()?;
        Some(Property {
            // `item1.EMAIL` groups, as Apple writes them.
            name: name.rsplit('.').next()?.to_ascii_uppercase(),
            params: parts.collect::<Vec<_>>().join(";").to_ascii_uppercase(),
            value,
        })
    }

    fn is_email(&self, wanted: &str) -> bool {
        let value = self.value.trim().trim_start_matches("mailto:");
        self.name == "EMAIL" && value.to_ascii_lowercase() == wanted
    }

    /// The key in the value, armoured or binary.
    fn key(&self) -> Option<Vec<u8>> {
        let value = self.value.trim();
        if let Some(rest) = value.strip_prefix("data:") {
            let (meta, data) = rest.split_once(',')?;
            return if meta.contains(";base64") {
                Self::base64(data)
            } else {
                Some(Self::unescaped(&Percent::decode(data)))
            };
        }
        if value.contains("-----BEGIN PGP PUBLIC KEY BLOCK-----") {
            return Some(Self::unescaped(value));
        }
        if self.params.contains("ENCODING=B") || self.params.contains("ENCODING=BASE64") {
            return Self::base64(value);
        }
        None
    }

    fn base64(text: &str) -> Option<Vec<u8>> {
        let clean: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        STANDARD.decode(clean.as_bytes()).ok()
    }

    fn unescaped(text: &str) -> Vec<u8> {
        text.replace("\\n", "\n").replace("\\N", "\n").into_bytes()
    }
}

/// One card, its folded lines joined.
pub struct Vcard {
    lines: Vec<String>,
}

impl Vcard {
    #[must_use]
    pub fn read(card: &str) -> Vcard {
        let mut lines: Vec<String> = Vec::new();
        for raw in card.split('\n') {
            let raw = raw.trim_end_matches('\r');
            // A line that starts with a space or a tab continues the last.
            match (raw.strip_prefix([' ', '\t']), lines.last_mut()) {
                (Some(rest), Some(last)) => last.push_str(rest),
                _ => lines.push(raw.to_string()),
            }
        }
        Vcard { lines }
    }

    fn properties(&self) -> impl Iterator<Item = Property<'_>> {
        self.lines.iter().filter_map(|line| Property::read(line))
    }

    /// The keys the card holds for `email`, when one of its `EMAIL` lines
    /// is that address: `KEY` as a `data:` URI (vCard 4) or `ENCODING=b`
    /// (vCard 3), or an armoured block in the value. A `KEY` that is a web
    /// address is not fetched.
    #[must_use]
    pub fn keys(&self, email: &str) -> Vec<Vec<u8>> {
        let wanted = email.to_ascii_lowercase();
        if !self.properties().any(|p| p.is_email(&wanted)) {
            return Vec::new();
        }
        self.properties()
            .filter(|p| p.name == "KEY")
            .filter_map(|p| p.key())
            .collect()
    }
}
