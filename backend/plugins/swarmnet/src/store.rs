//! The files `losos-swarm-net@<account>` reads and writes, on `/run`.

use crate::account::Account;
use crate::key::Key;
use crate::peers::Peers;
use losos_plugin::fs::WriteOptions;
use losos_plugin::{Config, Fs, Log};
use std::net::Ipv6Addr;

/// One account's folder.
#[derive(Debug, Clone)]
pub struct Store {
    dir: String,
    account: Account,
}

impl Store {
    #[must_use]
    pub fn of(account: Account) -> Self {
        Self {
            dir: Config::get_or("dir", "/run/losos-swarm-net"),
            account,
        }
    }

    fn plan(&self) -> String {
        format!("{}/plan/{}", self.dir, self.account.name())
    }

    fn read(path: &str) -> Option<String> {
        Fs::read_string_optional(path).ok().flatten()
    }

    /// Write `text` unless it is there already: the unit acts on a change.
    fn write(path: &str, text: &str) {
        if Self::read(path).as_deref() == Some(text) {
            return;
        }
        if let Err(error) = Fs::write(path, text.as_bytes(), WriteOptions::public()) {
            Log::warn(&format!("writing {path}: {error}"));
        }
    }

    /// This box's own data path address, once its key is there.
    #[must_use]
    pub fn own(&self) -> Option<Ipv6Addr> {
        let text = Self::read(&format!("{}/key", self.dir))?;
        Key::parse(&text).map(|key| key.address())
    }

    /// The addresses this daemon sends other boxes' traffic to, or nothing
    /// when it is not the daemon the data path belongs to.
    #[must_use]
    pub fn wanted(&self) -> Option<Vec<Ipv6Addr>> {
        let path = format!("{}/seen/{}/boxes", self.dir, self.account.name());
        let own = self.own();
        let text = Self::read(&path)?;
        let mut wanted: Vec<Ipv6Addr> = text
            .split_whitespace()
            .filter_map(|word| word.parse().ok())
            .filter(|address| Some(*address) != own)
            .collect();
        wanted.sort_unstable();
        wanted.dedup();
        Some(wanted)
    }

    #[must_use]
    pub fn peers(&self) -> Peers {
        Peers::parse(&Self::read(&format!("{}/peers", self.plan())).unwrap_or_default())
    }

    pub fn write_peers(&self, peers: &Peers) {
        let _ = Fs::create_dir(&self.plan(), Some(0o755));
        Self::write(&format!("{}/peers", self.plan()), &peers.render());
    }

    /// One rule file for each sandbox, and none for a sandbox that is gone.
    pub fn write_balancers(&self, rules: &[(String, String)]) {
        let plan = self.plan();
        if !rules.is_empty() {
            let _ = Fs::create_dir(&plan, Some(0o755));
        }
        for (sandbox, text) in rules {
            Self::write(&format!("{plan}/{sandbox}.nft"), text);
        }
        for entry in Fs::list(&plan).unwrap_or_default() {
            let Some(sandbox) = entry.name.strip_suffix(".nft") else {
                continue;
            };
            if !rules.iter().any(|(kept, _)| kept == sandbox) {
                let _ = Fs::remove_if_present(&format!("{plan}/{}", entry.name));
            }
        }
    }
}
