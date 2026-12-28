//! LosOS Mail: a mailbox for every person LosOS Login knows.
//!
//! The mail server is Stalwart 1.0 (`modules/mail.nix`), a service of its
//! own that runs as the `shared` user with its store in the shared data, so
//! it runs only while the box shares its storage; with sharing off there is
//! no mail here at all, page and API included. It listens on loopback only.
//! This daemon is the one client it has: the Mail page calls
//! `/api/mail/*`, and each call is made here, in JMAP, as the person
//! LosOS Login signed in.
//!
//! **Who a call is made as.** Stalwart's administrator, named in its
//! environment, may sign in as `<address>%<admin>` and act as the account
//! with that address ([`Admin::as_person`]). Only this daemon and
//! the server read its secret (`$LOSOS_MAIL_SECRET_FILE`), so a person
//! reaches their own mailbox through LosOS Login and nothing else: no
//! second password, and taking someone out of the people file takes their
//! mail away at the next call, because `crate::http` no longer recognises
//! them.
//!
//! **Accounts.** A person's account is made on their first call, with the
//! address `<name>@<domain>`. The domain is part of the server's settings
//! (`crate::mail_setup`); the account is made in its registry over JMAP
//! with the same administrator. Making it twice is harmless, so nothing has
//! to remember it across restarts; a map in memory saves the call after the
//! first.
//!
//! **HTML.** A message's HTML is never put into the Mail page. It is served
//! on its own URL (`html_response` in `crate::http`) under a policy that
//! sandboxes it and refuses every script and every load off the message,
//! and the page shows that URL in an `<iframe sandbox>`. Remote pictures
//! are therefore not loaded at all: they are how a sender learns that
//! someone read their mail.
//!
//! What a request asks in JMAP and what an answer means is
//! `losos-mail-core`'s; here are the socket, the secret, the clock, the
//! random bytes and the accounts already made.

use std::collections::BTreeMap;
use std::sync::Mutex;

mod calls;
mod server;

pub use losos_mail_core::*;
pub use server::{Config, Loopback};

use crate::people::{Listed, Person};

/// Mail as the HTTP handlers use it.
pub struct Mail {
    config: Option<Config>,
    transport: Box<dyn Transport>,
    /// People whose account exists, and the JMAP account id of each.
    accounts: Mutex<BTreeMap<String, String>>,
    /// The mail domain's id in the server's registry.
    domain_id: Mutex<Option<String>>,
    /// Secrets read once. A new secret means a new server, which means a
    /// restart of this daemon too (`modules/mail.nix`).
    secret: Mutex<Option<String>>,
}

impl Mail {
    pub(crate) fn new(config: Option<Config>, transport: Box<dyn Transport>) -> Mail {
        Mail {
            config,
            transport,
            accounts: Mutex::new(BTreeMap::new()),
            domain_id: Mutex::new(None),
            secret: Mutex::new(None),
        }
    }

    pub(crate) fn from_env() -> Mail {
        let config = Config::from_env();
        let addr = config.as_ref().map_or_default(|c| c.addr().clone());
        Mail::new(config, Box::new(Loopback::new(addr)))
    }

    /// The configuration, if mail is live on this box
    /// (`modules/mail.nix` sets the environment only then).
    pub fn open(&self) -> Option<&Config> {
        self.config.as_ref()
    }

    fn live(&self) -> Result<&Config, Refused> {
        self.open().ok_or_else(Refused::closed)
    }

    /// `name`'s address.
    pub fn address(&self, name: &str) -> Option<String> {
        self.config
            .as_ref()
            .map(|c| format!("{name}@{}", c.domain()))
    }

    fn lock<Held>(slot: &Mutex<Held>) -> std::sync::MutexGuard<'_, Held> {
        slot.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn secret(&self, config: &Config) -> Result<String, Refused> {
        let mut slot = Self::lock(&self.secret);
        if let Some(s) = slot.as_ref() {
            return Ok(s.clone());
        }
        let s = std::fs::read_to_string(config.secret_file())
            .map(|s| s.trim().to_string())
            .ok()
            .filter(|s| !s.is_empty())
            .ok_or_else(Refused::not_up)?;
        *slot = Some(s.clone());
        Ok(s)
    }

    /// Make sure `person` has a mailbox, and return their JMAP account id.
    fn account(&self, config: &Config, person: &Person) -> Result<String, Refused> {
        if let Some(id) = Self::lock(&self.accounts).get(person.name()) {
            return Ok(id.clone());
        }
        let registry = Registry::new(&*self.transport, self.secret(config)?);
        let domain_id = {
            let mut slot = Self::lock(&self.domain_id);
            if let Some(id) = slot.as_ref() {
                id.clone()
            } else {
                let id = registry.domain_id(config.domain())?;
                *slot = Some(id.clone());
                id
            }
        };
        registry.make_account(&domain_id, person.name(), person.display_name())?;
        let id = registry.account_id(person.name(), config.domain())?;
        Self::lock(&self.accounts).insert(person.name().clone(), id.clone());
        Ok(id)
    }

    /// `person`'s mailbox, their account made on the first call.
    fn session(&self, person: &Person) -> Result<Session<'_>, Refused> {
        let config = self.live()?;
        let account = self.account(config, person)?;
        let login = Login::person(person.name(), config.domain(), self.secret(config)?);
        Ok(Session::new(&*self.transport, login, account))
    }

    /// The people on this box, with their addresses, for the To field.
    pub fn neighbours(&self, people: &[Listed]) -> Vec<Neighbour> {
        let can_sign_in = people
            .iter()
            .filter(|p| !p.disabled())
            .map(|p| (p.name().as_str(), p.display_name().as_str()));
        self.config
            .as_ref()
            .map_or_default(|c| Neighbour::list(can_sign_in, c.domain()))
    }
}

#[cfg(test)]
mod tests;
