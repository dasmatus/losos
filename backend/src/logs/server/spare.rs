//! LosOS's sign-in for the logs: the spare key, or an administrator nginx
//! names. The headers are believed because only nginx and root can open the
//! socket, and nginx sets them on every request it sends here.

use losos_logs::{Access, Gate, Request};
use losos_logs_core::{Caller, SpareKey};
use std::path::PathBuf;

/// The spare key's file, and whether nginx names people.
pub struct Spare {
    token_file: Option<PathBuf>,
    identity: bool,
}

impl Spare {
    /// The key in `token_file` is read on every request. `identity`: nginx
    /// asks LosOS Login and names the person (`modules/identity.nix`).
    #[must_use]
    pub fn new(token_file: Option<PathBuf>, identity: bool) -> Self {
        Self {
            token_file,
            identity,
        }
    }

    pub(super) fn identity(&self) -> bool {
        self.identity
    }

    pub(super) fn key(&self) -> Option<SpareKey> {
        SpareKey::read(&std::fs::read_to_string(self.token_file.as_ref()?).ok()?)
    }

    /// Who `req` is from.
    #[must_use]
    pub fn caller(&self, req: &Request) -> Caller {
        Caller::read(|name| req.header(name), self.identity, self.key().as_ref())
    }
}

impl Gate for Spare {
    fn access(&self, req: &Request) -> Access {
        match self.caller(req) {
            Caller::Nobody => Access::Nobody,
            caller if caller.admin_by_groups() => Access::Admin,
            _ => Access::Refused,
        }
    }

    fn secrets(&self) -> Vec<String> {
        let key = self.key();
        key.iter().map(|key| key.as_str().to_string()).collect()
    }
}
