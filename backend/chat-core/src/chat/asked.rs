//! What a request to the client API carried, and what it may do.

use alloc::format;
use alloc::string::{String, ToString};

/// What a request to the client API carried, for LosOS Login's question.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(
    get,
    set(cookie, original_url, original_method),
    edit(original_url),
    build
)]
pub struct Asked {
    cookie: Option<String>,
    original_url: String,
    original_method: String,
    forwarded_for: String,
}

/// What `/internal/chat/authz` tells nginx.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Go on to the homeserver.
    Allow,
    /// No LosOS Login session (signed out, expired, removed): sign in.
    SignIn,
    /// Signed in, but not allowed this: a held person, or a token that is
    /// someone else's.
    Refuse,
}

/// Why a person on the box may not make a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// LosOS Login holds them to their own account.
    Held,
    /// A moderator muted them, and the request says something.
    Muted,
}

impl Asked {
    /// Whether the request came without a LosOS Login cookie, as another
    /// Matrix app's does.
    #[must_use]
    pub fn is_app(&self) -> bool {
        self.cookie.as_deref().is_none_or(str::is_empty)
    }

    /// What the question to LosOS Login is known by: the cookie and the
    /// address. Chat's paths share one rule there, so the path is no part.
    #[must_use]
    pub fn key(&self) -> String {
        let cookie = self.cookie.as_deref().unwrap_or("");
        format!("{cookie}\n{}", self.forwarded_for)
    }

    /// Why a person may not make this request, whatever their token. `muted`
    /// is asked only about someone who is not held.
    #[must_use]
    pub fn refusal(&self, held: bool, muted: impl FnOnce() -> bool) -> Option<Refusal> {
        if held {
            return Some(Refusal::Held);
        }
        (muted() && self.speaks()).then_some(Refusal::Muted)
    }

    /// Whether the request says something others see: a message, a reaction,
    /// an edit or a redaction, a room's state, a new room, an invite, a
    /// profile change or an upload. A muted person's are refused.
    #[must_use]
    pub fn speaks(&self) -> bool {
        if self.reads() {
            return false;
        }
        let url = self.original_url.as_str();
        let path = url.split('?').next().unwrap_or(url);
        ["/send/", "/state/", "/redact/", "/invite", "/profile/"]
            .iter()
            .any(|part| path.contains(part))
            || path.ends_with("/createRoom")
            || (path.contains("/media/") && path.contains("/upload"))
    }

    /// Whether this is a step of signing in, which an app takes before it
    /// has a token: the versions, the login flows, the login itself and the
    /// single sign-on addresses the browser passes through.
    #[must_use]
    pub fn signs_in(&self) -> bool {
        let url = self.original_url.as_str();
        let path = url::Url::parse(url).map_or_else(
            |_| url.split('?').next().unwrap_or(url).to_string(),
            |parsed| parsed.path().to_string(),
        );
        let get = self.reads();
        let post = self.original_method.eq_ignore_ascii_case("POST");
        let login = ["/_matrix/client/r0/login", "/_matrix/client/v3/login"];
        let passes = |rest: &str| rest == "/cas/ticket" || rest.starts_with("/sso/redirect");
        (path == "/_matrix/client/versions" && get)
            || (login.contains(&path.as_str()) && (get || post))
            || (get
                && login
                    .iter()
                    .any(|flow| path.strip_prefix(flow).is_some_and(passes)))
    }

    /// Whether the method only reads.
    fn reads(&self) -> bool {
        let method = self.original_method.as_str();
        method.eq_ignore_ascii_case("GET") || method.eq_ignore_ascii_case("HEAD")
    }
}

#[cfg(test)]
mod tests;
