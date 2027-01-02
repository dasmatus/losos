//! Somebody on GitHub or Forgejo.

use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(new)]
pub struct Person {
    login: String,
}

impl Person {
    /// The name they have there.
    #[must_use]
    pub fn name(person: Option<&Person>) -> &str {
        person.map_or("ghost", |known| known.login.as_str())
    }
}
