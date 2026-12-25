//! A person for the tests.

use super::*;

impl Person {
    /// Someone whose cloud login is their LosOS Login name.
    pub(crate) fn named(login: &str, name: &str) -> Self {
        Person {
            login: login.into(),
            public: login.into(),
            name: name.into(),
        }
    }
}
