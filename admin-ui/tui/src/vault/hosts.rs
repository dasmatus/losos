//! The boxes and edges a person signed in to.

use super::{HostKind, HostRecord, Vault, SERVICE};
use crate::problem::Result;

impl Vault {
    /// # Errors
    /// When the keychain refuses the item.
    /// # Panics
    /// Never: a host record always serialises.
    pub fn put_host(&self, record: &HostRecord) -> Result<()> {
        let kind = match record.kind {
            HostKind::Box => "box",
            HostKind::Edge => "edge",
        };
        let json = serde_json::to_string(record).expect("a host record serialises");
        self.keychain.store(
            &[("service", SERVICE), ("kind", "host"), ("url", &record.url)],
            &format!("losos {kind} {}", record.url),
            &json,
        )
    }

    /// # Errors
    /// When the keychain cannot be read.
    pub fn get_host(&self, url: &str) -> Result<Option<HostRecord>> {
        Ok(self
            .keychain
            .lookup(&[("service", SERVICE), ("kind", "host"), ("url", url)])?
            .and_then(|s| serde_json::from_str(&s).ok()))
    }

    /// Every pinned host, by URL. An item this client cannot read is skipped.
    /// # Errors
    /// When the keychain cannot be read.
    pub fn list_hosts(&self) -> Result<Vec<HostRecord>> {
        let mut hosts: Vec<HostRecord> = self
            .keychain
            .search(&[("service", SERVICE), ("kind", "host")])?
            .into_iter()
            .filter_map(|i| serde_json::from_str(i.secret()).ok())
            .collect();
        hosts.sort_by(|a, b| a.url.cmp(&b.url));
        Ok(hosts)
    }

    /// # Errors
    /// When the keychain refuses to clear the item.
    pub fn remove_host(&self, url: &str) -> Result<()> {
        self.keychain
            .clear(&[("service", SERVICE), ("kind", "host"), ("url", url)])
    }
}
