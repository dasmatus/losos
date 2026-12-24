//! Who may call which route: `backend/sections.json`, compiled in and read
//! by `losos-people-core`'s [`SectionTable`]. A route the table does not
//! name is for administrators only.
//!
//! `modules/identity.nix` reads the same file for the public routes nginx
//! lets through without asking LosOS Login, so the two cannot disagree.

use std::sync::OnceLock;

use losos_people_core::sections::SectionTable;

use crate::people::Person;

fn table() -> &'static SectionTable {
    static TABLE: OnceLock<SectionTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        SectionTable::parse(include_str!("../sections.json")).expect("backend/sections.json parses")
    })
}

/// [`SectionTable::section`].
#[must_use]
pub fn section(method: &str, pattern: &str) -> &'static str {
    table().section(method, pattern)
}

/// [`SectionTable::allows`].
pub(crate) fn allows(person: &Person, method: &str, section: &str) -> bool {
    table().allows(person, method, section)
}

/// [`SectionTable::guest_allows`].
pub(crate) fn guest_allows(method: &str, pattern: &str, section: &str) -> bool {
    table().guest_allows(method, pattern, section)
}

/// [`SectionTable::is_speech`].
pub(crate) fn speech(method: &str, pattern: &str) -> bool {
    table().is_speech(method, pattern)
}

/// [`SectionTable::edge_allows`].
pub(crate) fn edge_allows(method: &str, section: &str) -> bool {
    table().edge_allows(method, section)
}

/// [`SectionTable::names`].
#[must_use]
pub fn names() -> Vec<&'static str> {
    table().names()
}

/// [`SectionTable::usable`], for `GET /api/me`.
#[must_use]
pub fn usable(person: &Person) -> Vec<&'static str> {
    table().usable(person)
}

#[cfg(test)]
mod tests;
