//! A request and a box for the tests.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_chat_core::companion::Client;
use losos_people_core::directory::Computer;
use losos_people_core::person::Person;
use losos_people_core::sections::SectionTable;
use serde_json::{json, Value};

use crate::identity::{Known, Presented};
use crate::reach::House;

pub(super) struct Request<'a>(pub(super) bool, pub(super) &'a [(&'a str, &'a str)]);

impl Presented for Request<'_> {
    fn header(&self, name: &str) -> Option<&str> {
        let found = self.1.iter().find(|(key, _)| *key == name)?;
        Some(found.1).filter(|text| !text.is_empty())
    }

    fn is_loopback(&self) -> bool {
        self.0
    }
}

/// A box with the people anna (administrator), eva (chat) and gus (guest).
pub(super) struct Home(SectionTable, Option<&'static str>);

impl Home {
    pub(super) fn new() -> Self {
        let table = include_str!("../../../sections.json");
        Self(SectionTable::parse(table).unwrap(), None)
    }

    /// The same box, joined to an edge gateway.
    pub(super) fn joined() -> Self {
        Self(Self::new().0, Some("https://gw"))
    }

    pub(super) fn someone(name: &str, groups: &[&str]) -> Person {
        Person::build()
            .name(name.to_string())
            .display_name(name.to_string())
            .groups(groups.iter().map(ToString::to_string).collect::<Vec<_>>())
            .done()
    }
}

impl Known for Home {
    fn is_admin_token(&self, presented: &str) -> bool {
        presented == "spare"
    }

    fn is_managing_edge(&self, presented: Option<&str>) -> bool {
        presented == Some("edge")
    }

    fn signs_in(&self) -> bool {
        true
    }

    fn person(&self, name: &str) -> Option<Person> {
        match name {
            "anna" => Some(Self::someone(name, &["losos-admins"])),
            "eva" => Some(Self::someone(name, &["losos-chat"])),
            _ => None,
        }
    }

    fn computer(&self, _token: &str) -> Option<Computer> {
        None
    }

    fn login(&self, token: &str, host: &str) -> Option<(String, Client)> {
        assert_eq!(host, "box.local");
        let client = match token.rsplit('_').next()? {
            "companion" => Client::Companion,
            "backups" => Client::Backups,
            _ => Client::Tui,
        };
        Some(("anna".to_string(), client))
    }

    fn as_agent(&self, person: Person) -> Person {
        Self::someone(person.name(), &[])
    }
}

impl House for Home {
    fn sections(&self) -> &SectionTable {
        &self.0
    }

    fn agent_refusal(&self, _: &str, method: &str, _: &str, _: Option<&str>) -> Option<String> {
        (method != "GET").then(|| "not granted".to_string())
    }

    fn gateway(&self) -> Option<String> {
        self.1.map(ToString::to_string)
    }

    fn muted(&self, person: &str) -> Option<Value> {
        (person == "eva").then(|| json!({ "by": "anna" }))
    }
}
