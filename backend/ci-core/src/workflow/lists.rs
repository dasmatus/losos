//! The places of a workflow that take one text or a list of them.

use crate::expr::Loose;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use serde_json::Value;

/// `branches: main` and `branches: [main, dev]`.
pub(super) struct Texts;

impl Texts {
    /// The texts, or none where the value is neither.
    pub(super) fn of(value: Option<&Value>) -> Option<Vec<String>> {
        match value? {
            Value::String(text) => Some(vec![text.clone()]),
            Value::Array(items) => Some(items.iter().map(Loose::to_text).collect()),
            _ => None,
        }
    }
}
