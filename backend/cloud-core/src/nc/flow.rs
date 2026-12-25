//! Login Flow v2: where the app opens the browser, where it polls, and
//! the app password it gets once.

use crate::util::Href;
use alloc::format;
use alloc::string::String;
use serde_json::{json, Value};

/// A sign-in at the box reached under `origin`.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Flow<'a> {
    origin: &'a str,
}

impl Flow<'_> {
    /// The answer to a sign-in just started.
    #[must_use]
    pub fn started(&self, poll: &str, login: &str) -> Value {
        let origin = self.origin;
        json!({
            "poll": { "token": poll, "endpoint": format!("{origin}/index.php/login/v2/poll") },
            "login": format!("{origin}/index.php/login/v2/flow/{login}"),
        })
    }

    /// The answer to the poll that finds the sign-in allowed.
    #[must_use]
    pub fn granted(&self, login: &str, password: &str) -> Value {
        json!({
            "server": self.origin,
            "loginName": login,
            "appPassword": password,
        })
    }

    /// The poll's token, `token=<poll token>` in a form body.
    #[must_use]
    pub fn token(form: &str) -> String {
        form.split('&')
            .find_map(|part| part.strip_prefix("token="))
            .map_or_default(Href::decode_lossy)
    }
}

#[cfg(test)]
mod tests;
