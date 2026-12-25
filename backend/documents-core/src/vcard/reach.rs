//! The box's own ways to reach someone: Matrix IDs and mesh addresses.

use alloc::format;
use alloc::string::{String, ToString};

use super::Contact;

impl Contact {
    /// A Matrix user ID, `@local:server`, when `said` is one: lower-case
    /// local part of the characters Matrix allows, a server name with no
    /// spaces.
    #[must_use]
    pub fn matrix_id(said: &str) -> Option<String> {
        let said = said.trim();
        let (local, server) = said.strip_prefix('@')?.split_once(':')?;
        let local_ok = !local.is_empty()
            && local.chars().all(|letter| {
                letter.is_ascii_lowercase() || letter.is_ascii_digit() || "._=-/+".contains(letter)
            });
        let server_ok = !server.is_empty()
            && server
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || ".-:[]".contains(letter));
        (local_ok && server_ok && said.len() <= 255).then(|| said.to_string())
    }

    /// A Matrix user ID from the ways a card may write one:
    /// `matrix:u/name:server`, `matrix:@name:server`, an
    /// `https://matrix.to/#/@name:server` link, or the bare ID.
    #[must_use]
    pub fn matrix_from_uri(said: &str) -> Option<String> {
        let said = said.trim();
        let id = if let Some(rest) = said.strip_prefix("matrix:") {
            let rest = rest.split(['?', '#']).next().unwrap_or("");
            match rest.strip_prefix("u/") {
                Some(user) => format!("@{user}"),
                None => rest.to_string(),
            }
        } else if let Some(rest) = said
            .strip_prefix("https://matrix.to/#/")
            .or_else(|| said.strip_prefix("http://matrix.to/#/"))
        {
            rest.split('?').next().unwrap_or("").to_string()
        } else {
            said.to_string()
        };
        let id = id
            .replace("%40", "@")
            .replace("%3A", ":")
            .replace("%3a", ":");
        Contact::matrix_id(&id)
    }

    /// A mesh address, `name@box`, as LosOS Cloud's mesh sharing takes it.
    #[must_use]
    pub fn mesh_address(said: &str) -> Option<String> {
        let said = said.trim();
        let (name, host) = said.split_once('@')?;
        let name_ok = !name.is_empty()
            && name.len() <= 32
            && name.chars().all(|letter| {
                letter.is_ascii_lowercase() || letter.is_ascii_digit() || "._-".contains(letter)
            });
        let host_ok = !host.is_empty()
            && host.len() <= 253
            && host
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || ".-".contains(letter));
        (name_ok && host_ok).then(|| said.to_ascii_lowercase())
    }
}
