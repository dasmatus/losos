//! A review, as GitHub lists it.

use super::Person;
use crate::records::ReviewState;
use alloc::string::String;
use serde::Deserialize;
/// Somebody's verdict on a pull request.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(id))]
pub struct Reviewed {
    id: i64,
    body: Option<String>,
    user: Option<Person>,
    state: String,
    submitted_at: Option<String>,
    commit_id: Option<String>,
}

impl Reviewed {
    /// `None` for one not sent yet, and one that was dismissed.
    #[must_use]
    pub fn state(&self) -> Option<ReviewState> {
        ReviewState::parse(&self.state.to_ascii_lowercase())
    }

    #[must_use]
    pub fn body(&self) -> &str {
        self.body.as_deref().unwrap_or("")
    }

    #[must_use]
    pub fn author(&self) -> String {
        Person::name(self.user.as_ref())
    }

    #[must_use]
    pub fn commit(&self) -> &str {
        self.commit_id.as_deref().unwrap_or("")
    }

    #[must_use]
    pub fn submitted_at(&self) -> Option<&str> {
        self.submitted_at.as_deref()
    }
}
