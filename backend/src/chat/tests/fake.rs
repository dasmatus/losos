//! A homeserver in memory: accounts, devices and tokens, enough of the
//! client API for lososd's calls.

use super::super::*;
use super::{Known, Shared};
use serde_json::json;
use std::collections::BTreeSet;

#[derive(Default, losos_fields::Fields)]
#[fields(get, edit)]
pub(in crate::chat) struct Fake {
    state: Mutex<FakeState>,
}

#[derive(Default, losos_fields::Fields)]
#[fields(
    get(accounts, tokens, events, hidden, calls, next),
    set(down),
    edit(accounts, tokens, events, next)
)]
pub(in crate::chat) struct FakeState {
    accounts: HashMap<String, String>,
    /// token -> (user, device)
    tokens: HashMap<String, (String, String)>,
    events: HashMap<String, Value>,
    hidden: Vec<String>,
    calls: Vec<String>,
    next: u32,
    down: bool,
}

impl FakeState {
    pub(in crate::chat) fn ok(body: Value) -> Reply {
        Reply::build().status(200).headers(vec![]).body(body).done()
    }

    pub(in crate::chat) fn no(status: u16, code: &str) -> Reply {
        Reply::build()
            .status(status)
            .headers(vec![])
            .body(json!({ "errcode": code }))
            .done()
    }

    /// Accounts, devices and tokens.
    fn answer(&mut self, method: &str, path: &str, token: &str, body: &Value) -> Reply {
        let route = path.split('?').next().unwrap();
        match (method, route) {
            ("GET", "/_matrix/client/versions") => Self::ok(json!({"versions": ["v1.2"]})),
            ("POST", "/_matrix/client/v3/register") => {
                assert_eq!(token, Known::ServiceToken.text());
                let name = body["username"].as_str().unwrap().to_string();
                if self.accounts.contains_key(&name) {
                    return Self::no(400, "M_USER_IN_USE");
                }
                self.accounts.insert(name.clone(), String::new());
                Self::ok(json!({ "user_id": format!("@{name}:mattbox.local") }))
            }
            ("POST", "/_matrix/client/v3/login") => {
                assert_eq!(token, Known::ServiceToken.text());
                let name = body["identifier"]["user"].as_str().unwrap().to_string();
                if !self.accounts.contains_key(&name) {
                    return Self::no(403, "M_FORBIDDEN");
                }
                self.next += 1;
                let device = body["device_id"]
                    .as_str()
                    .map_or_else(|| format!("DEV{}", self.next), str::to_string);
                let t = format!("tok{}", self.next);
                let user = format!("@{name}:mattbox.local");
                self.tokens
                    .insert(t.clone(), (user.clone(), device.clone()));
                Self::ok(json!({ "user_id": user, "access_token": t, "device_id": device }))
            }
            ("POST", "/_matrix/client/v3/logout/all") => {
                let Some((user, _)) = self.tokens.get(token).cloned() else {
                    return Self::no(401, "M_UNKNOWN_TOKEN");
                };
                self.tokens.retain(|_, (u, _)| *u != user);
                Self::ok(json!({}))
            }
            ("GET", "/_matrix/client/v3/devices") => {
                assert_eq!(token, Known::ServiceToken.text());
                let user = path
                    .split("user_id=")
                    .nth(1)
                    .unwrap()
                    .replace("%40", "@")
                    .replace("%3A", ":");
                let devices: BTreeSet<&String> = self
                    .tokens
                    .values()
                    .filter(|(u, _)| *u == user)
                    .map(|(_, d)| d)
                    .collect();
                let listed: Vec<Value> =
                    devices.iter().map(|d| json!({ "device_id": d })).collect();
                Self::ok(json!({ "devices": listed }))
            }
            ("GET", "/_matrix/client/v3/joined_rooms") => {
                assert_eq!(token, Known::ServiceToken.text());
                if path.ends_with("user_id=%40matus%3Amattbox.local") {
                    Self::ok(
                        json!({ "joined_rooms": ["!owners:mattbox.local", "!lobby:mattbox.local"] }),
                    )
                } else {
                    Self::ok(json!({ "joined_rooms": ["!lobby:mattbox.local"] }))
                }
            }
            ("GET", "/_matrix/client/v3/account/whoami") => match self.tokens.get(token) {
                Some((user, device)) => Self::ok(json!({ "user_id": user, "device_id": device })),
                None => Self::no(401, "M_UNKNOWN_TOKEN"),
            },
            _ => self.rooms(method, path, token, body),
        }
    }
}

impl Homeserver for Shared<Fake> {
    fn call(
        &self,
        method: &str,
        path: &str,
        token: &str,
        body: Option<&Value>,
    ) -> Result<Reply, ChatError> {
        let mut state = self.0.state.lock().unwrap();
        if state.down {
            return Err(ChatError::NotUp);
        }
        state.calls.push(format!("{method} {path}"));
        let body = body.cloned().unwrap_or(Value::Null);
        Ok(state.answer(method, path, token, &body))
    }
}
