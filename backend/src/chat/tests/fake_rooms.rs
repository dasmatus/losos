//! The in-memory homeserver's profiles, OpenID, rooms and events.

use super::super::*;
use super::fake::FakeState;
use super::Known;
use serde_json::json;

impl FakeState {
    /// Profiles, OpenID, rooms and events.
    pub(in crate::chat) fn rooms(
        &mut self,
        method: &str,
        path: &str,
        token: &str,
        body: &Value,
    ) -> Reply {
        let route = path.split('?').next().unwrap();
        match (method, route) {
            (_, p) if p.contains("/displayname") => {
                let name = p.split('/').nth(5).unwrap().to_string();
                let name = name.replace("%40", "@").replace("%3A", ":");
                let local = name
                    .trim_start_matches('@')
                    .split(':')
                    .next()
                    .unwrap()
                    .to_string();
                if method == "PUT" {
                    let dn = body["displayname"].as_str().unwrap().to_string();
                    self.accounts_mut().insert(local, dn);
                    Self::ok(json!({}))
                } else {
                    Self::ok(
                        json!({ "displayname": self.accounts().get(&local).cloned().unwrap_or_default() }),
                    )
                }
            }
            ("POST", p) if p.ends_with("/openid/request_token") => {
                assert_eq!(token, Known::ServiceToken.text());
                let user = path
                    .split("user_id=")
                    .nth(1)
                    .unwrap()
                    .replace("%40", "@")
                    .replace("%3A", ":");
                assert!(p.contains(&user.replace('@', "%40").replace(':', "%3A")));
                Self::ok(
                    json!({ "access_token": format!("openid-{user}"), "token_type": "Bearer",
                           "matrix_server_name": Known::Server.text(), "expires_in": 3600 }),
                )
            }
            ("POST", "/_matrix/client/v3/createRoom") => {
                assert_eq!(token, Known::ServiceToken.text());
                *self.next_mut() += 1;
                let room = format!("!room{}:mattbox.local", self.next());
                self.events_mut()
                    .insert(room.clone(), json!({ "as": path, "body": body }));
                Self::ok(json!({ "room_id": room }))
            }
            ("POST", p) if p.ends_with("/join") => Self::ok(json!({ "joined": path })),
            ("PUT", p) if p.contains("/send/m.room.message/") => {
                let n = self.calls().len();
                self.events_mut()
                    .insert(format!("sent{n}"), json!({ "path": path, "body": body }));
                Self::ok(json!({ "event_id": "$sent" }))
            }
            ("GET", p) if p.contains("/event/") => {
                if !self.tokens().contains_key(token) {
                    return Self::no(401, "M_UNKNOWN_TOKEN");
                }
                let id = p.rsplit('/').next().unwrap().replace("%24", "$");
                if self.hidden().contains(&id) {
                    return Self::no(404, "M_NOT_FOUND");
                }
                match self.events().get(&id) {
                    Some(e) => Self::ok(e.clone()),
                    None => Self::no(404, "M_NOT_FOUND"),
                }
            }
            _ => Self::no(404, "M_UNRECOGNIZED"),
        }
    }
}
