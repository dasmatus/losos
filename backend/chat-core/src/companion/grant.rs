//! What LosOS Login says about one token, and whom it lets in.

use alloc::string::{String, ToString};

use serde_json::Value;

/// What LosOS Login said about one token.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(person), copy(client), new)]
pub struct Grant {
    /// The sign-in name of the person who approved the client.
    person: String,
    /// Which client LosOS Login issued it to.
    client: Client,
}

/// The public clients of LosOS Login whose tokens lososd takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Client {
    /// The LosOS companion in someone's AI tools.
    Companion,
    /// LosOS Desktop's backups.
    Backups,
    /// The terminal client (`losos`). It acts as the person, with their role.
    Tui,
}

/// The ids those clients are registered under at LosOS Login.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct ClientIds<'a> {
    companion: &'a str,
    backups: &'a str,
    tui: &'a str,
}

impl ClientIds<'_> {
    /// The client registered as `id`, when it is one of these.
    fn client(&self, id: &str) -> Option<Client> {
        if id == self.companion {
            Some(Client::Companion)
        } else if id == self.backups {
            Some(Client::Backups)
        } else if id == self.tui {
            Some(Client::Tui)
        } else {
            None
        }
    }
}

impl Grant {
    /// The grant in an introspection answer, and how many seconds it has
    /// left, when it is an active token of one of `clients` and `names`
    /// takes the person's name for one of this box's.
    #[must_use]
    pub fn judge(
        answer: &Value,
        now_secs: i64,
        clients: &ClientIds<'_>,
        names: &dyn Fn(&str) -> bool,
    ) -> Option<(Grant, u64)> {
        let field = |name: &str| answer.get(name).and_then(Value::as_str);
        if answer.get("active").and_then(Value::as_bool) != Some(true) {
            return None;
        }
        let client = clients.client(field("client_id")?)?;
        let person = field("username").filter(|name| names(name))?;
        let exp = answer.get("exp").and_then(Value::as_i64)?;
        let left = u64::try_from(exp - now_secs)
            .ok()
            .filter(|secs| *secs > 0)?;
        Some((
            Grant {
                person: person.to_string(),
                client,
            },
            left,
        ))
    }
}

#[cfg(test)]
mod tests;
