//! The system's own store, where there is one: Windows' Credential Manager,
//! the Keychain on macOS and iOS.

use keyring::{Entry, Error};

use super::{unavailable, Attributes, Item, Keychain};
use crate::problem::Result;

/// One entry of the service `losos` for each set of attributes.
pub(super) struct NativeKeychain;

impl NativeKeychain {
    fn entry(attributes: Attributes<'_>) -> Result<Entry> {
        let named: Vec<String> = attributes
            .iter()
            .filter(|(name, _)| *name != "service")
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        Entry::new("losos", &named.join(" ")).map_err(|error| unavailable(&error.to_string()))
    }
}

impl Keychain for NativeKeychain {
    fn store(&self, attributes: Attributes<'_>, _label: &str, secret: &str) -> Result<()> {
        NativeKeychain::entry(attributes)?
            .set_password(secret)
            .map_err(|error| unavailable(&error.to_string()))
    }

    fn lookup(&self, attributes: Attributes<'_>) -> Result<Option<String>> {
        match NativeKeychain::entry(attributes)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(unavailable(&error.to_string())),
        }
    }

    /// The store finds only what is asked for by its whole name.
    fn search(&self, attributes: Attributes<'_>) -> Result<Vec<Item>> {
        let found = self.lookup(attributes)?;
        let item = |secret| Item {
            label: String::new(),
            secret,
        };
        Ok(found.map(item).into_iter().collect())
    }

    fn clear(&self, attributes: Attributes<'_>) -> Result<()> {
        match NativeKeychain::entry(attributes)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(unavailable(&error.to_string())),
        }
    }
}
