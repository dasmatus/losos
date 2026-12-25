//! Signing a device in for a person, and the token that proves who they are
//! to another box.

use alloc::format;
use alloc::string::{String, ToString};

use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Named, Owner, Reply, Service};

/// A device signed in for a person.
#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub user_id: String,
    pub access_token: String,
    pub device_id: String,
}

impl Session {
    /// Whose the session's token is.
    #[must_use]
    pub fn owner(&self) -> Owner {
        Owner {
            user_id: self.user_id.clone(),
            device_id: self.device_id.clone(),
        }
    }

    /// The session in a login answer for `user_id`.
    fn read(answer: &Reply, user_id: &str) -> Result<Session, ChatError> {
        let field = |key: &str| {
            let given = answer.text(key).map(str::to_string);
            given.ok_or_else(|| ChatError::odd(&format!("no {key} in the login answer")))
        };
        let session = Session {
            user_id: field("user_id")?,
            access_token: field("access_token")?,
            device_id: field("device_id")?,
        };
        if session.user_id != user_id {
            return Err(ChatError::odd("the login answer names someone else"));
        }
        Ok(session)
    }

    /// A device ID a page may ask for again: what a homeserver makes
    /// (letters, digits, `-` and `_`), and no more.
    fn valid_device_id(id: &str) -> bool {
        (1..=32).contains(&id.len())
            && id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    }

    /// What a page calls itself: 64 characters at most, on one line.
    fn clean_device_name(name: &str) -> String {
        name.chars()
            .filter(|letter| !letter.is_control())
            .take(64)
            .collect::<String>()
            .trim()
            .to_string()
    }
}

impl Service<'_> {
    /// Sign a device in for `name`, whose account is `user_id`. `device` is
    /// the device the page had, to keep; `device_name` what it calls itself.
    ///
    /// # Errors
    /// When the homeserver cannot be asked, refuses, or answers for someone else.
    pub fn session(
        &self,
        name: &str,
        user_id: &str,
        device: Option<&str>,
        device_name: Option<&str>,
    ) -> Result<Session, ChatError> {
        let called = device_name.map(Session::clean_device_name);
        let called = called.filter(|given| !given.is_empty());
        let mut login = Self::login(name, called.as_deref().unwrap_or("LosOS Chat"));
        if let Some(device) = device.filter(|id| Session::valid_device_id(id)) {
            login["device_id"] = json!(device);
        }
        let answer = self.call("POST", "/_matrix/client/v3/login", Some(&login))?;
        Session::read(&answer.accepted()?, user_id)
    }

    /// A Matrix OpenID token for `who`, whose account is `user_id`: it tells
    /// another box their chat address and nothing else.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or gives no token.
    pub fn openid(&self, who: Named<'_>, user_id: &str) -> Result<Value, ChatError> {
        let path = format!(
            "/_matrix/client/v3/user/{}/openid/request_token",
            user_id.encoded()
        );
        let answer = self.call_as(user_id, "POST", &path, Some(&json!({})))?;
        let access_token = answer.granted("access_token")?;
        let expires_in = answer.body.get("expires_in").cloned();
        Ok(json!({
            "access_token": access_token,
            "token_type": "Bearer",
            "matrix_server_name": self.server_name,
            "expires_in": expires_in.unwrap_or(json!(3600)),
            "user_id": user_id,
            "display_name": who.shown(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::scripted::Scripted;
    use super::{json, ChatError, Session};

    #[test]
    fn a_device_name_is_one_short_line_and_a_device_id_what_a_server_makes() {
        assert_eq!(Session::clean_device_name(" Fire\r\nfox "), "Firefox");
        assert_eq!(Session::clean_device_name(&"x".repeat(90)).len(), 64);
        assert!(Session::valid_device_id("DEV_1-a"));
        assert!(!Session::valid_device_id(""));
        assert!(!Session::valid_device_id("../../x"));
        assert!(!Session::valid_device_id(&"D".repeat(33)));
    }

    #[test]
    fn a_login_answer_for_someone_else_opens_nothing() {
        let hs = Scripted::always(json!({
            "user_id": "@matus:mattbox.local", "access_token": "tok", "device_id": "DEV1",
        }));
        let service = hs.service();
        let ok = service.session("matus", "@matus:mattbox.local", Some("DEV1"), Some("\n"));
        assert_eq!(ok.unwrap().device_id, "DEV1");
        let sent = hs.last();
        assert_eq!(sent.body["device_id"], "DEV1");
        assert_eq!(sent.body["initial_device_display_name"], "LosOS Chat");
        let wrong = service.session("eva", "@eva:mattbox.local", None, None);
        assert!(matches!(
            wrong,
            Err(ChatError::Homeserver { status: 200, .. })
        ));
        assert!(hs.last().body.get("device_id").is_none());
    }
}
