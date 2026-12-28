//! The account and its quota, as the apps show it.

use serde_json::{json, Value};

/// A person and how much room they have.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(name), build)]
pub struct Account<'a> {
    login: &'a str,
    name: &'a str,
    email: &'a str,
    /// When they were last here, in milliseconds since the epoch.
    last_login: i64,
    free: u64,
    used: u64,
    /// How much of the room is used, in percent with two decimals.
    relative: f64,
}

impl Account<'_> {
    /// All the room there is: what is used and what is left.
    #[must_use]
    pub fn total(used: u64, free: u64) -> u64 {
        used.saturating_add(free)
    }

    #[must_use]
    pub fn document(&self) -> Value {
        let email = if self.email.is_empty() {
            Value::Null
        } else {
            Value::String(self.email.into())
        };
        json!({
            "enabled": true,
            "storageLocation": "",
            "id": self.login,
            "lastLogin": self.last_login,
            "backend": "LosOS",
            "subadmin": [],
            "quota": {
                "free": self.free,
                "used": self.used,
                "total": Self::total(self.used, self.free),
                "relative": self.relative,
                "quota": -3,
            },
            "email": email,
            "additional_mail": [],
            "displayname": self.name,
            "display-name": self.name,
            "phone": "",
            "address": "",
            "website": "",
            "twitter": "",
            "groups": [],
            "language": "en",
            "locale": "",
            "backendCapabilities": { "setDisplayName": false, "setPassword": false },
        })
    }
}

#[cfg(test)]
mod tests;
