//! What the page asks for once the password was right.

use alloc::string::{String, ToString};

use losos_sign_in_core::factor::totp::Totp;
use losos_sign_in_core::token::Token;
use serde_json::{json, Value};

/// The ticket for the code, and the app to set up first when there is none.
#[derive(Debug)]
pub struct Next {
    ticket: Token,
    new: Option<Totp>,
    name: String,
}

impl Next {
    pub(crate) fn new(ticket: Token, new: Option<Totp>, name: &str) -> Self {
        Self {
            ticket,
            new,
            name: name.to_string(),
        }
    }

    /// What the code has to come with.
    #[must_use]
    pub fn ticket(&self) -> &Token {
        &self.ticket
    }

    /// The app to set up first.
    #[must_use]
    pub fn app(&self) -> Option<&Totp> {
        self.new.as_ref()
    }

    /// The answer to the page; the app's secret only for one being set up.
    #[must_use]
    pub fn document(&self, host: &str) -> Value {
        json!({
            "ticket": self.ticket.expose(),
            "app": self.app().map(|app| json!({
                "secret": app.base32(),
                "uri": app.uri(&self.name, host),
            })),
        })
    }
}
