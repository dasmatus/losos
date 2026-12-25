//! Names and addresses: reading them, checking them, writing them.

use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde::Serialize;
use serde_json::Value;

use crate::fields::Fields;
use crate::Encoded;

/// A name and an address.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct Address {
    name: Option<String>,
    email: String,
}

impl Address {
    /// Whether `addr` is an address mail can be sent to: one `@`, a local
    /// part, a dotted domain, nothing that could break a header.
    #[must_use]
    pub fn valid(addr: &str) -> bool {
        let Some((local, domain)) = addr.split_once('@') else {
            return false;
        };
        !local.is_empty()
            && local.len() <= 64
            && domain.len() <= 253
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
            && !domain.contains("..")
            && addr
                .chars()
                .all(|c| c.is_ascii_graphic() || (!c.is_control() && !c.is_whitespace()))
            && !addr.contains(['<', '>', ',', ';', '"', '(', ')', '[', ']', '\\'])
            && !domain.contains('@')
    }

    /// The addresses in one member of a JMAP message.
    pub(crate) fn list(member: Option<&Value>) -> Vec<Address> {
        member.and_then(Value::as_array).map_or_default(|a| {
            a.iter()
                .filter_map(|x| {
                    Some(Address {
                        name: Fields::new(x)
                            .text("name")
                            .filter(|s| !s.is_empty())
                            .map(str::to_string),
                        email: Fields::new(x).text("email")?.to_string(),
                    })
                })
                .collect()
        })
    }

    /// `Name <address>`, the name quoted or encoded as it needs.
    #[must_use]
    pub fn mailbox(name: Option<&str>, email: &str) -> String {
        match name.map(str::trim).filter(|n| !n.is_empty()) {
            None => email.to_string(),
            Some(n) if n.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ') => {
                format!("{n} <{email}>")
            }
            Some(n) if n.is_ascii() => format!(
                "\"{}\" <{email}>",
                n.replace(['\\', '"'], "")
                    .replace(|c: char| c.is_control(), "")
            ),
            Some(n) => format!("{} <{email}>", Encoded::words(n)),
        }
    }
}

/// Someone on this box the page can offer as a recipient.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get(address))]
#[serde(rename_all = "camelCase")]
pub struct Neighbour {
    name: String,
    display_name: String,
    address: String,
}

impl Neighbour {
    /// The people who can sign in, given as name and display name, each
    /// once, with their addresses in `domain`.
    pub fn list<'a>(
        people: impl Iterator<Item = (&'a str, &'a str)>,
        domain: &str,
    ) -> Vec<Neighbour> {
        let mut seen = BTreeSet::new();
        people
            .filter(|(name, _)| seen.insert(*name))
            .map(|(name, display_name)| Neighbour {
                name: name.to_string(),
                display_name: display_name.to_string(),
                address: format!("{name}@{domain}"),
            })
            .collect()
    }
}
