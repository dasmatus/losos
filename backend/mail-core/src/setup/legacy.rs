//! The copy from a Stalwart 0.15 store.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use serde_json::Value;

use crate::fields::Fields;

/// What the copy takes from the old server.
pub struct Legacy;

impl Legacy {
    /// The people of a 0.15 server, from its `GET /api/principal`: name and
    /// display name of every individual whose name lososd could have made
    /// (`is_person`); nothing else was ever there.
    pub fn people(resp: &Value, is_person: impl Fn(&str) -> bool) -> Vec<(String, String)> {
        resp.pointer("/data/items")
            .and_then(Value::as_array)
            .map_or_default(|items| {
                items
                    .iter()
                    .map(Fields::new)
                    .filter(|p| p.text("type") == Some("individual"))
                    .filter_map(|p| {
                        let name = p.text("name").filter(|n| is_person(n))?;
                        let shown = p.text("description").unwrap_or(name);
                        Some((name.to_string(), shown.to_string()))
                    })
                    .collect()
            })
    }

    /// What Vandelay copies: the mail, its folders, the identities a person
    /// sends as and their filters. Calendars, contacts and files live in
    /// LosOS Cloud, never here.
    #[must_use]
    pub fn copied() -> &'static str {
        "mailbox,email,identity,sievescript"
    }
}
