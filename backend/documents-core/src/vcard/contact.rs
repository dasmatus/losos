//! One contact: the fields the Contacts page edits.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// A name split into its parts (`N`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Name {
    pub family: String,
    pub given: String,
    pub additional: String,
    pub prefix: String,
    pub suffix: String,
}

impl Name {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.in_order().iter().all(|part| part.trim().is_empty())
    }

    /// "Prefix Given Additional Family Suffix", skipping empty parts.
    #[must_use]
    pub fn joined(&self) -> String {
        self.in_order()
            .iter()
            .map(|part| part.trim())
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The parts in the order they are said.
    fn in_order(&self) -> [&str; 5] {
        [
            &self.prefix,
            &self.given,
            &self.additional,
            &self.family,
            &self.suffix,
        ]
    }
}

/// An email, phone or link with what kind it is: `home`, `work`,
/// `mobile`, `fax`, `other`, or a label the exporter wrote.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Labelled {
    pub value: String,
    pub label: String,
}

/// A postal address (`ADR`), without the post office box and extended
/// parts, which nobody fills in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Address {
    pub street: String,
    pub locality: String,
    pub region: String,
    pub code: String,
    pub country: String,
    pub label: String,
}

impl Address {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        [
            &self.street,
            &self.locality,
            &self.region,
            &self.code,
            &self.country,
        ]
        .iter()
        .all(|part| part.trim().is_empty())
    }
}

/// One contact, as a card gave it and as the Contacts page edits it. The
/// photo is not here: it travels apart ([`super::Card::photo`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Contact {
    /// What the contact is called (`FN`).
    pub name: String,
    #[serde(skip_serializing_if = "Name::is_empty")]
    pub n: Name,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub nickname: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub org: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub emails: Vec<Labelled>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub phones: Vec<Labelled>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<Address>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<Labelled>,
    /// The card's `CATEGORIES`: the person's own words for this contact,
    /// such as "Family" or "Work". Stored in the card, so a phone sees them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// `YYYY-MM-DD`, or `--MM-DD` when the year is not known.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub birthday: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// A Matrix user ID, `@name:server`, to chat with or call.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub matrix: String,
    /// The person's mesh address, `name@box`, to share files with.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mesh: String,
    /// The card's `UID`, so importing the same file again updates rather
    /// than doubles.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub uid: String,
}
