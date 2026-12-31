//! A change to a Compose file, as a place and the value it gets. The box
//! makes it in the file itself, so comments and order stay.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use serde_json::{json, Value};

/// One step of the way to a place.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    Key(String),
    Place(usize),
}

/// A place, and its new value; `None` takes it away.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Edit {
    path: Vec<Step>,
    value: Option<Value>,
}

impl Edit {
    /// The path as `yq` writes it, `None` when a key holds anything but
    /// letters, digits, dots, dashes and underscores.
    #[must_use]
    pub fn expression(&self) -> Option<String> {
        let mut out = String::new();
        for step in &self.path {
            match step {
                Step::Key(key) if Self::is_key(key) => {
                    let _ = write!(out, "[\"{key}\"]");
                }
                Step::Key(_) => return None,
                Step::Place(place) => {
                    let _ = write!(out, "[{place}]");
                }
            }
        }
        Some([".", &out].concat())
    }

    fn is_key(key: &str) -> bool {
        !key.is_empty()
            && key
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '-' | '_'))
    }

    /// Make the change in `document`.
    pub fn apply(&self, document: &mut Value) {
        let Some((last, way)) = self.path.split_last() else {
            return;
        };
        let mut at = document;
        for step in way {
            at = match step {
                Step::Key(key) => {
                    if at.is_null() {
                        *at = json!({});
                    }
                    match at.as_object_mut() {
                        Some(map) => map.entry(key.clone()).or_insert(Value::Null),
                        None => return,
                    }
                }
                Step::Place(place) => match at.get_mut(*place) {
                    Some(next) => next,
                    None => return,
                },
            };
        }
        self.put(at, last);
    }

    fn put(&self, at: &mut Value, last: &Step) {
        if at.is_null() {
            *at = json!({});
        }
        match (last, at, &self.value) {
            (Step::Key(key), Value::Object(map), Some(value)) => {
                map.insert(key.clone(), value.clone());
            }
            (Step::Key(key), Value::Object(map), None) => {
                map.shift_remove(key);
            }
            (Step::Place(place), Value::Array(items), Some(value)) if *place == items.len() => {
                items.push(value.clone());
            }
            (Step::Place(place), Value::Array(items), Some(value)) => {
                if let Some(old) = items.get_mut(*place) {
                    *old = value.clone();
                }
            }
            (Step::Place(place), Value::Array(items), None) if *place < items.len() => {
                items.remove(*place);
            }
            _ => {}
        }
    }
}
