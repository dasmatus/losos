//! Who may call which route, read from `backend/sections.json`.
//!
//! Each section of the admin pages is a group, `losos-<section>`. A route
//! the table does not name is `admin`, so a new one is closed.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;

use crate::person::Person;

/// `backend/sections.json`.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get(sections, private, guests, speech, edge, managed, routes))]
pub struct SectionTable {
    /// The group that reads every section and changes none.
    viewers: String,
    sections: Vec<String>,
    /// Sections the viewers do not read: reports and who is muted.
    private: Vec<String>,
    /// The `signed-in` routes that change something and that a guest may
    /// still call.
    guests: Vec<String>,
    /// The routes a muted person may not call.
    speech: Vec<String>,
    /// The sections a managing company edge reaches.
    edge: Vec<String>,
    /// The routes that wait while an edge gateway keeps the people and the
    /// sign-in rules of this box.
    managed: Vec<String>,
    routes: BTreeMap<String, String>,
}

impl SectionTable {
    /// Read the table.
    ///
    /// # Errors
    /// When `text` is not one.
    pub fn parse(text: &str) -> serde_json::Result<SectionTable> {
        serde_json::from_str(text)
    }

    fn route(method: &str, pattern: &str) -> String {
        format!("{} {pattern}", method.to_ascii_uppercase())
    }

    /// The section a route is in: `public`, `internal`, `signed-in`, `admin`
    /// or a name.
    #[must_use]
    pub fn section(&self, method: &str, pattern: &str) -> &str {
        self.routes
            .get(&Self::route(method, pattern))
            .map_or("admin", String::as_str)
    }

    /// Whether `person` may call `method` on a route in `section`. `public`
    /// takes no sign-in, `signed-in` any account, `admin` an administrator;
    /// `internal` is asked by nginx alone, for its own decisions, and `edge` by
    /// the gateway this box joined.
    #[must_use]
    pub fn allows(&self, person: &Person, method: &str, section: &str) -> bool {
        if section == "edge" {
            return false;
        }
        if person.is_admin() {
            return true;
        }
        match section {
            "public" | "signed-in" => true,
            "admin" | "internal" => false,
            named => {
                person.groups().contains(&format!("losos-{named}"))
                    || (method.eq_ignore_ascii_case("GET")
                        && !self.private.iter().any(|private| private == named)
                        && person.groups().contains(&self.viewers))
            }
        }
    }

    /// Whether a guest may call `method` on `pattern`, a route in `section`:
    /// reading anything signed in, and of what changes something only what
    /// the `guests` list names. Named sections stay as their groups say.
    #[must_use]
    pub fn guest_allows(&self, method: &str, pattern: &str, section: &str) -> bool {
        section != "signed-in"
            || method.eq_ignore_ascii_case("GET")
            || self.guests.contains(&Self::route(method, pattern))
    }

    /// Whether `method` on `pattern` is speaking: sending mail, changing
    /// what others see on a profile. A muted person may not.
    #[must_use]
    pub fn is_speech(&self, method: &str, pattern: &str) -> bool {
        self.speech.contains(&Self::route(method, pattern))
    }

    /// Whether the gateway of this box decides what `method` on `pattern`
    /// changes, so nobody does it here.
    #[must_use]
    pub fn is_managed(&self, method: &str, pattern: &str) -> bool {
        self.managed.contains(&Self::route(method, pattern))
    }

    /// Whether the local edge gateway that manages this box may call
    /// `method` on a route in `section`. Never an `admin` route, so the edge
    /// cannot let itself in further or read the recovery code.
    #[must_use]
    pub fn edge_allows(&self, method: &str, section: &str) -> bool {
        match section {
            "public" | "edge" => true,
            "signed-in" => method.eq_ignore_ascii_case("GET"),
            "admin" => false,
            named => self.edge.iter().any(|open| open == named),
        }
    }

    /// Every named section, in the table's order: the parts of the box a
    /// person can be given one by one on the Users pane.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.sections.iter().map(String::as_str).collect()
    }

    /// The named sections `person` can use: the admin pages show the panes
    /// these open and hide the rest.
    #[must_use]
    pub fn usable(&self, person: &Person) -> Vec<&str> {
        let mut names = self.names();
        names.retain(|section| self.allows(person, "GET", section));
        names
    }
}
