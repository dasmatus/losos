//! The mail domain, and the accounts made in it.

use alloc::{
    format,
    string::{String, ToString},
};

use serde_json::{json, Value};

use super::Calls;

/// The domain addresses are made in, as the registry keeps it.
pub struct Domain;

impl Domain {
    /// The call that lists the domains, to find one's id.
    #[must_use]
    pub fn list_call() -> Value {
        json!(["x:Domain/get", { "ids": null, "properties": ["id", "name"] }, "d"])
    }

    /// The id of `domain` in the list the server answered.
    /// # Errors
    /// When the answer has no such domain.
    pub fn id(resp: &Value, domain: &str) -> Result<String, String> {
        Calls::answer(resp, "x:Domain/get")?
            .get("list")
            .and_then(Value::as_array)
            .and_then(|l| {
                l.iter()
                    .find(|d| d.get("name").and_then(Value::as_str) == Some(domain))
            })
            .and_then(|d| d.get("id").and_then(Value::as_str))
            .map(str::to_string)
            .ok_or_else(|| format!("the mail server has no domain {domain}"))
    }
}

/// A person's account.
pub struct Account;

impl Account {
    /// The call that makes `name`'s account under the domain `domain_id`.
    /// Nobody signs in to it with a password: lososd acts as them.
    #[must_use]
    pub fn call(domain_id: &str, name: &str, description: &str) -> Value {
        json!(["x:Account/set", { "create": { "a": {
            "@type": "User",
            "name": name,
            "domainId": domain_id,
            "description": description,
        } } }, "a"])
    }

    /// Whether the answer made the account or found it made.
    /// # Errors
    /// When the answer says the account was not made.
    pub fn made(resp: &Value) -> Result<(), String> {
        let args = Calls::answer(resp, "x:Account/set")?;
        if args.pointer("/created/a").is_some() {
            return Ok(());
        }
        let why = args
            .pointer("/notCreated/a")
            .cloned()
            .unwrap_or(Value::Null);
        let kind = why.get("type").and_then(Value::as_str).unwrap_or_default();
        // Making it twice is harmless: the name is the account's key.
        if kind == "alreadyExists" || kind == "primaryKeyViolation" {
            return Ok(());
        }
        Err(format!("the mail server would not make the account: {why}"))
    }
}
