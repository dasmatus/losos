//! Somebody on GitHub.

use alloc::format;
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Person {
    login: String,
}

impl Person {
    /// The name kept with what they wrote: `octocat@github`. No account of
    /// the box can be called that, so nobody here is taken for its author.
    #[must_use]
    pub fn name(person: Option<&Person>) -> String {
        let login = person.map_or("ghost", |known| known.login.as_str());
        format!("{login}@github")
    }
}
