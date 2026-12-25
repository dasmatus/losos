//! What LosOS Login says about one token, and whom it lets in.

use alloc::string::{String, ToString};

use serde_json::Value;

/// What LosOS Login said about one token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    /// The sign-in name of the person who approved the client.
    pub person: String,
    /// Which client LosOS Login issued it to.
    pub client: Client,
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
#[derive(Debug, Clone, Copy)]
pub struct ClientIds<'a> {
    pub companion: &'a str,
    pub backups: &'a str,
    pub tui: &'a str,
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
mod tests {
    use super::{Client, ClientIds, Grant};
    use serde_json::{json, Value};

    fn active(client: &str) -> Value {
        json!({
            "active": true,
            "client_id": client,
            "exp": 2_000,
            "iat": 1_000,
            "iss": "https://mattbox.local/auth",
            "scope": "openid profile offline_access",
            "sub": "591cb911-c903-418e-8695-1661716b8f70",
            "username": "matus",
        })
    }

    fn judge(answer: &Value, now_secs: i64) -> Option<(Grant, u64)> {
        let clients = ClientIds {
            companion: "losos-companion",
            backups: "losos-backups",
            tui: "losos-tui",
        };
        Grant::judge(answer, now_secs, &clients, &|name| {
            name.bytes().all(|byte| byte.is_ascii_lowercase())
        })
    }

    #[test]
    fn an_active_companion_token_names_its_person() {
        let (grant, left) = judge(&active("losos-companion"), 1_500).unwrap();
        assert_eq!(grant.person, "matus");
        assert_eq!(grant.client, Client::Companion);
        assert_eq!(left, 500);
    }

    #[test]
    fn a_backups_token_says_it_is_the_backups() {
        let (grant, _) = judge(&active("losos-backups"), 1_500).unwrap();
        assert_eq!(grant.person, "matus");
        assert_eq!(grant.client, Client::Backups);
    }

    #[test]
    fn a_terminal_token_is_the_person_who_approved_it() {
        let (grant, _) = judge(&active("losos-tui"), 1_500).unwrap();
        assert_eq!(grant.person, "matus");
        assert_eq!(grant.client, Client::Tui);
    }

    #[test]
    fn another_clients_token_an_old_one_or_an_inactive_one_is_nobody() {
        assert_eq!(judge(&active("gitlab"), 1_500), None);
        assert_eq!(judge(&active("losos-companion"), 2_000), None);
        assert_eq!(judge(&json!({ "active": false }), 1_500), None);
        let mut odd = active("losos-companion");
        odd["username"] = json!("Matus Smith");
        assert_eq!(judge(&odd, 1_500), None);
        let mut nameless = active("losos-companion");
        nameless.as_object_mut().unwrap().remove("username");
        assert_eq!(judge(&nameless, 1_500), None);
    }
}
