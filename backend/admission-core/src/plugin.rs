//! What a plugin may call and which headers pass between it and a request.

use alloc::string::{String, ToString};

use losos_people_core::person::Person;
use losos_people_core::sections::SectionTable;

use crate::person::Closed;

/// Who a plugin's call to another route is made as.
#[derive(Debug, Clone, PartialEq)]
pub enum Caller {
    /// The spare key, or the box itself.
    Box,
    /// Nobody signed in.
    Anonymous,
    /// The edge that manages the box.
    Edge,
    /// A signed-in person.
    Person(Person),
}

impl Caller {
    /// The section check for a call a plugin dispatches, the rule an
    /// arriving call is held to.
    ///
    /// # Errors
    /// The sentence that refuses it.
    pub fn check(&self, table: &SectionTable, method: &str, route: &str) -> Result<(), String> {
        let section = table.section(method, route);
        let why = match self {
            Self::Box => return Ok(()),
            Self::Anonymous => (section != "public").then_some("unauthorized"),
            Self::Edge => (!table.edge_allows(method, section))
                .then_some("the edge may not use this part of the box"),
            Self::Person(person) => {
                Closed::to(table, person, method, section).map(Closed::sentence)
            }
        };
        why.map_or(Ok(()), |why| Err(why.to_string()))
    }
}

/// Headers on their way to or from a plugin, by lower-case name.
#[derive(Debug, Clone, Copy)]
pub struct Header;

impl Header {
    /// Whether a plugin sees this header of a request: not the credentials
    /// the box already spent.
    #[must_use]
    pub fn reaches_plugin(name: &str) -> bool {
        !matches!(name, "authorization" | "cookie" | "x-losos-edge")
    }

    /// Whether a header of a plugin's answer is passed on: not the ones that
    /// are the transport's business.
    #[must_use]
    pub fn leaves_plugin(name: &str) -> bool {
        !matches!(
            name,
            "content-length" | "transfer-encoding" | "connection" | "keep-alive" | "upgrade"
        )
    }
}
