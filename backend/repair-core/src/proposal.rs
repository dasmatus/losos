//! OpenCode's changes, checked and turned into edits of the service's own
//! Compose file.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{json, Value};

use super::edits::Edits;
use super::{Change, Edit, Kind, Shown};

/// Why an answer is not used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("the answer is not in the form that was asked for")]
    Shape,
    #[error("the answer changes nothing, or too much at once")]
    Count,
    #[error("the answer names a service or a volume the app does not have")]
    Unknown,
    #[error("the answer changes something a repair may not change")]
    Reach,
    #[error("the answer uses a placeholder it was not given")]
    Placeholder,
    #[error("the answer writes a password of its own")]
    WeakSecret,
    #[error("the answer lets people in without signing in")]
    SignIn,
    #[error("the answer sends the service to another address")]
    Outside,
    #[error("the answer puts a shell command in the service")]
    Shell,
    #[error("the version cannot change while the service holds data")]
    HoldsData,
    #[error("the answer would make the service look healthy without being so")]
    FakeHealth,
    #[error("OpenCode tried to use a tool it may not use")]
    Tool,
}

/// Changes the box may make.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get)]
pub struct Proposal {
    edits: Vec<Edit>,
    /// Each change for the pages: where and what, never a value.
    told: Vec<Value>,
}

/// How many changes one repair may make.
#[derive(Debug, Clone, Copy)]
enum Most {
    Changes = 16,
}

impl Proposal {
    /// Check `changes` against the file OpenCode was `shown`. `draw` gives
    /// the text of a new secret of so many characters.
    ///
    /// # Errors
    /// The first change that is refused refuses them all.
    pub fn check(
        kind: Kind,
        compose: &Value,
        shown: &Shown,
        changes: &[Change],
        draw: &mut dyn FnMut(usize) -> String,
    ) -> Result<Self, Refused> {
        if changes.is_empty() || changes.len() > Most::Changes as usize {
            return Err(Refused::Count);
        }
        let mut made: Vec<(usize, String)> = Vec::new();
        let mut secret = |number: usize, chars: usize| {
            if let Some((_, text)) = made.iter().find(|(one, _)| *one == number) {
                return text.clone();
            }
            let text = draw(chars);
            made.push((number, text.clone()));
            text
        };
        let mut edits = Edits::new(kind, compose, shown.veil());
        let mut told = Vec::new();
        for change in changes {
            edits.take(change, &mut secret)?;
            told.push(json!({
                "service": shown.veil().name(change.service()),
                "set": change.set().code(),
                "name": shown.veil().name(change.name()).unwrap_or(change.name()),
                "removed": change.to().is_null(),
            }));
        }
        let edits = edits.done();
        let proposal = Self { edits, told };
        if proposal.over(compose) == *compose {
            return Err(Refused::Count);
        }
        Ok(proposal)
    }

    /// `compose` with the changes made.
    #[must_use]
    pub fn over(&self, compose: &Value) -> Value {
        let mut changed = compose.to_owned();
        for edit in &self.edits {
            edit.apply(&mut changed);
        }
        changed
    }
}
