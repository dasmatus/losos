//! The mark that says a person is an adult or a child, and who set it.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Age {
    Adult,
    Child,
}

impl Age {
    #[must_use]
    pub fn parse(said: &str) -> Option<Age> {
        match said {
            "adult" => Some(Age::Adult),
            "child" => Some(Age::Child),
            _ => None,
        }
    }
}

/// Who set a person's age mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum By {
    /// A Binance purchase the person started finished.
    Binance,
    /// An administrator, in People.
    Admin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(since), copy(age, by), build)]
pub struct Mark {
    age: Age,
    by: By,
    /// Seconds since the epoch.
    since: u64,
}
