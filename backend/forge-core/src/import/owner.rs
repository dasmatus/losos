//! Whoever has several repositories on a site.

use alloc::string::String;
use serde::Deserialize;

/// How the repositories of a person or a group are asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    /// Those of the person the token belongs to, private ones too.
    Mine,
    /// An organisation's, a group's or a workspace's.
    Group,
    Person,
    /// A person GitLab knows by number.
    Number(i64),
}

/// A person, as GitHub, Forgejo and GitLab describe one.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(id))]
pub struct Person {
    id: i64,
    login: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
}

impl Person {
    /// Whether it is an organisation after all.
    #[must_use]
    pub fn is_group(&self) -> bool {
        self.kind.as_deref() == Some("Organization")
    }

    #[must_use]
    pub fn is(&self, login: &str) -> bool {
        self.login
            .as_deref()
            .is_some_and(|known| known.eq_ignore_ascii_case(login))
    }
}

/// Anything a site has to say of a group: that it is there.
#[derive(Debug, Clone, Deserialize)]
pub struct Group {}
