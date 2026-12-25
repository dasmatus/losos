//! What an API lets in from outside.

use losos_graph::{Route, Schema};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Arc;

/// `kept.json`: the routes that stay reachable, each with the reason.
#[derive(Deserialize)]
struct Kept {
    kept: BTreeMap<String, String>,
}

/// One API: its schema, and the routes below its prefix that answer a
/// request from outside.
#[derive(Clone)]
pub struct Door {
    prefix: &'static str,
    schema: Schema,
    kept: Arc<[Route]>,
}

impl Door {
    /// The door of the API below `prefix`, from the text of its schema and
    /// of its `kept.json`.
    /// # Panics
    /// When either does not parse. Both are built into the program, and the
    /// tests open every door.
    #[must_use]
    pub fn new(prefix: &'static str, schema: &str, kept: &str) -> Door {
        let kept: Kept = serde_json::from_str(kept).expect("kept.json parses");
        let routes = kept.kept.keys().map(|spelled| {
            Route::parse(spelled).unwrap_or_else(|| panic!("kept.json: {spelled:?} is no route"))
        });
        Door {
            prefix,
            schema: Schema::parse(schema)
                .unwrap_or_else(|refused| panic!("{prefix}'s schema: {refused}")),
            kept: routes.collect(),
        }
    }

    /// Where the API's addresses begin.
    pub(crate) fn prefix(&self) -> &'static str {
        self.prefix
    }

    /// The API's fields and the routes they call.
    pub(crate) fn schema(&self) -> &Schema {
        &self.schema
    }

    /// Whether a request from outside may reach `path`, taken as it came: a
    /// path spelled in another way fits no route and stays shut.
    pub(crate) fn lets_in(&self, method: &str, path: &str) -> bool {
        // A HEAD asks for what the GET would answer.
        let method = if method == "HEAD" { "GET" } else { method };
        self.kept
            .iter()
            .any(|route| *route.method() == method && Self::fits(route.pattern(), path))
    }

    /// Whether `path` is one of `pattern`'s, a `{name}` standing for any one
    /// segment.
    fn fits(pattern: &str, path: &str) -> bool {
        let (mut wanted, mut given) = (pattern.split('/'), path.split('/'));
        loop {
            match (wanted.next(), given.next()) {
                (None, None) => return true,
                (Some(slot), Some(segment)) if slot.starts_with('{') && !segment.is_empty() => {}
                (Some(word), Some(segment)) if word == segment => {}
                _ => return false,
            }
        }
    }
}

#[cfg(test)]
mod tests;
