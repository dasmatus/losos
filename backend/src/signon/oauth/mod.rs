//! LosOS Login as an OAuth 2.0 provider for the box's own clients: the
//! device code flow (RFC 8628) with rotating refresh tokens, revocation
//! (RFC 7009) and introspection (RFC 7662), at the paths Authelia served
//! them, so the terminal, the companion and LosOS Desktop's backups sign
//! in as before. Clients come from a file ([`clients`]).

pub mod answer;
pub mod clients;
pub mod device;
pub mod device_rows;
pub mod endpoints;
pub mod exchange;
pub mod handoff;
pub mod http;
pub mod inspect;
pub mod page;
pub mod refresh;
pub mod store;
pub mod token_rows;

#[cfg(test)]
mod digest_tests;

pub use losos_sign_in_core::oauth::{codes, digest, policy, problem, screen};

use crate::people::{People, Person, LOCKED};
use crate::signon::rules::Level;
use clients::Clients;
use store::Grants;
use token_rows::TokenRow;

/// What the token endpoint hands out.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(access_token))]
pub struct Issued {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: u64,
    scope: String,
}

/// Who a new pair of tokens is for, and what was allowed.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Holding<'a> {
    name: &'a str,
    level: Level,
    scope: &'a str,
    host: &'a str,
}

/// The provider: its clients, its store, and the people file.
#[derive(losos_fields::Fields)]
#[fields(get(grants))]
pub struct Oauth {
    clients: Clients,
    grants: Grants,
    people: People,
}

impl Oauth {
    /// A provider for `clients`, keeping tokens in `grants`, checking
    /// people against `people`.
    #[must_use]
    pub fn new(clients: Clients, grants: Grants, people: People) -> Oauth {
        Oauth {
            clients,
            grants,
            people,
        }
    }

    /// `name` if they may hold a token: known, enabled and not held to
    /// their own account.
    pub(crate) fn holder(&self, name: &str) -> Option<Person> {
        let person = self.people.get(name).unwrap_or_else(|e| {
            tracing::error!(error = %e, "reading the people file");
            None
        })?;
        (!person.groups().iter().any(|group| group == LOCKED)).then_some(person)
    }

    /// Whether whoever `row` was issued to may still hold it: also not when
    /// their account was disabled or removed since, and is back.
    pub(crate) fn still_held(&self, row: &TokenRow) -> bool {
        self.holder(row.name()).is_some()
            && self
                .people
                .holding(row.name(), row.issued())
                .is_ok_and(|person| person.is_some())
    }

    /// The display name of client `id`, for the approval page.
    #[must_use]
    pub fn client_name(&self, id: &str) -> Option<String> {
        self.clients.get(id).map(|client| client.name().clone())
    }

    /// Delete expired tokens and device codes; the binary calls this on
    /// a timer.
    pub fn sweep(&self, now: u64) {
        if let Err(e) = self.grants.sweep(now) {
            tracing::error!(error = %e, "sweeping OAuth tokens");
        }
    }
}
