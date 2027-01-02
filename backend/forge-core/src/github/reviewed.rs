//! A review, as GitHub lists it.

use super::Person;
use crate::import::Moment;
use crate::records::ReviewState;
use alloc::string::String;
use serde::Deserialize;
/// Somebody's verdict on a pull request.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(id, comments_count), build)]
pub struct Reviewed {
    id: i64,
    body: Option<String>,
    user: Option<Person>,
    state: String,
    #[serde(default, deserialize_with = "Moment::read_any")]
    submitted_at: Option<String>,
    commit_id: Option<String>,
    /// How many lines it is about, which only Forgejo says.
    #[serde(default)]
    comments_count: i64,
}

impl Reviewed {
    /// `None` for one not sent yet, and one that was dismissed.
    #[must_use]
    pub fn state(&self) -> Option<ReviewState> {
        match self.state.as_str() {
            "REQUEST_CHANGES" => Some(ReviewState::ChangesRequested),
            "COMMENT" => Some(ReviewState::Commented),
            other => ReviewState::parse(&other.to_ascii_lowercase()),
        }
    }

    #[must_use]
    pub fn body(&self) -> &str {
        self.body.as_deref().unwrap_or("")
    }

    #[must_use]
    pub fn author(&self) -> &str {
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
