//! The two servers lososd asks, and lososd's own voice at the homeserver.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

use super::{Asked, ChatError, Encoded as _, UserId};

/// One answer from a server on loopback.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get(status, body), take(body), build)]
pub struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: Value,
}

impl Reply {
    /// A header's value, by its name in any case.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The homeserver's own name for what went wrong, or nothing.
    #[must_use]
    pub fn errcode(&self) -> String {
        self.text("errcode").unwrap_or("").to_string()
    }

    /// A string in the body.
    pub(super) fn text(&self, key: &str) -> Option<&str> {
        self.body.get(key).and_then(Value::as_str)
    }

    /// The error this answer is.
    pub(super) fn refusal(&self) -> ChatError {
        ChatError::Homeserver {
            status: self.status,
            errcode: self.errcode(),
        }
    }

    /// The answer when it is a 200, and the error it is otherwise.
    pub(super) fn accepted(self) -> Result<Reply, ChatError> {
        if self.status == 200 {
            Ok(self)
        } else {
            Err(self.refusal())
        }
    }

    /// The string `key` of a 200, which any other answer refuses.
    pub(super) fn granted(&self, key: &str) -> Result<String, ChatError> {
        self.text(key)
            .filter(|_| self.status == 200)
            .map(str::to_string)
            .ok_or_else(|| self.refusal())
    }
}

/// The homeserver's client API, as lososd calls it.
pub trait Homeserver: Send + Sync {
    /// `path` is already encoded and may carry a query. `token` is sent as
    /// `Authorization: Bearer`.
    /// # Errors
    /// When Synapse cannot be reached or answers an error.
    fn call(
        &self,
        method: &str,
        path: &str,
        token: &str,
        body: Option<&Value>,
    ) -> Result<Reply, ChatError>;
}

/// LosOS Login's answer about a request: the person with their groups, or
/// nobody.
pub type SignedIn = Option<(String, Vec<String>)>;

/// LosOS Login, asked about a request.
pub trait LoginGate: Send + Sync {
    /// # Errors
    /// When the sign-in service cannot be asked.
    fn ask(&self, asked: &Asked) -> Result<SignedIn, ChatError>;
}

/// lososd at the homeserver: the application service, which makes the
/// accounts of this server and speaks for every one of them.
#[derive(losos_fields::Fields)]
#[fields(get(homeserver, server_name))]
pub struct Service<'a> {
    homeserver: &'a dyn Homeserver,
    server_name: &'a str,
    token: String,
}

impl<'a> Service<'a> {
    /// The service with its `token`, on the server of `server_name`.
    #[must_use]
    pub fn new(homeserver: &'a dyn Homeserver, server_name: &'a str, token: String) -> Self {
        Self {
            homeserver,
            server_name,
            token,
        }
    }

    /// The Matrix user ID of a sign-in name on this box.
    #[must_use]
    pub fn user_id(&self, name: &str) -> String {
        UserId::of(name, self.server_name)
    }

    /// One call as the service itself.
    pub(super) fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Reply, ChatError> {
        self.homeserver.call(method, path, &self.token, body)
    }

    /// One call as the user `user_id`, which goes at the end of the query.
    pub(super) fn call_as(
        &self,
        user_id: &str,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Reply, ChatError> {
        let joint = if path.contains('?') { '&' } else { '?' };
        let path = format!("{path}{joint}user_id={}", user_id.encoded());
        self.call(method, &path, body)
    }
}
