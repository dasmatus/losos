//! What curl reads and answers when a report goes to GitHub. A token never
//! goes on a command line: it is a line of curl's configuration.

use crate::output::CurlConfig;
use alloc::format;
use alloc::string::String;
use serde_json::Value;

/// One request to GitHub through curl.
pub struct GitHubCall;

impl GitHubCall {
    /// The configuration that posts a form, `encoded` as one string.
    #[must_use]
    pub fn form(encoded: &str) -> String {
        format!(
            "header = \"Accept: application/json\"\ndata = {}\n",
            CurlConfig::quoted(encoded)
        )
    }

    /// The configuration that reads as the person `token` belongs to.
    #[must_use]
    pub fn get(token: &str) -> String {
        format!(
            "header = \"Accept: application/json\"\nheader = {}\n\
             header = \"X-GitHub-Api-Version: 2022-11-28\"\n",
            CurlConfig::quoted(&format!("Authorization: Bearer {token}"))
        )
    }

    /// The configuration that posts JSON as that person.
    #[must_use]
    pub fn post(token: &str) -> String {
        format!(
            "{}header = \"Content-Type: application/json\"\n",
            Self::get(token)
        )
    }

    /// The status and the JSON in `output`, the body and then the status on
    /// a line of its own. A status that is no number is 0, a body that is no
    /// JSON is null.
    #[must_use]
    pub fn answer(output: &[u8]) -> (u16, Value) {
        let text = String::from_utf8_lossy(output);
        let (body, status) = text.rsplit_once('\n').unwrap_or(("", &text));
        let status = status.trim().parse().unwrap_or(0);
        (status, serde_json::from_str(body).unwrap_or(Value::Null))
    }

    /// What the person is told when curl failed with `errors`.
    #[must_use]
    pub fn unreachable(errors: &[u8]) -> String {
        let why = String::from_utf8_lossy(errors);
        format!(
            "Could not reach GitHub: {}",
            why.trim().trim_start_matches("curl: ")
        )
    }
}

#[cfg(test)]
mod tests;
