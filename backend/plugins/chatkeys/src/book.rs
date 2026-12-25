//! A person's seals, one per passkey, and the routes' work on them. The
//! files are behind [`Store`], so the rules are tested without a host.

use crate::seal::{Invalid, Seal};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// What a person keeps: at most [`Limit::Seals`] seals, one per passkey.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Book {
    pub seals: Vec<Seal>,
}

/// Where books live: a file per person on the box.
pub trait Store {
    /// The person's book; empty when they have none yet.
    ///
    /// # Errors
    /// A file that cannot be read or parsed.
    fn load(&mut self, name: &str) -> anyhow::Result<Book>;
    /// Write the person's book.
    ///
    /// # Errors
    /// A file that cannot be written.
    fn save(&mut self, name: &str, book: &Book) -> anyhow::Result<()>;
    /// Whether there was a book to remove.
    ///
    /// # Errors
    /// A file that cannot be removed.
    fn remove(&mut self, name: &str) -> anyhow::Result<bool>;
}

/// A `PUT` body: a seal, and whether it starts over.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Put {
    pub seal: Seal,
    /// A new recovery key: every older seal opens a key that no longer
    /// works, so they go.
    #[serde(default)]
    pub fresh: Option<bool>,
}

/// How many seals a person may keep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// Passkeys a person may seal with: a few devices on a few host names.
    Seals = 16,
}

impl Limit {
    /// The limit as a count.
    #[must_use]
    pub fn count(self) -> usize {
        self as usize
    }
}

impl Book {
    /// The answer every route gives.
    #[must_use]
    pub fn view(&self) -> Value {
        json!({ "seals": self.seals })
    }

    /// Put `seal` in place of its passkey's, or beside the others.
    ///
    /// # Errors
    /// A misshapen seal, or one host too many.
    pub fn put(&mut self, put: Put) -> Result<(), Invalid> {
        let seal = put.seal.check()?;
        if put.fresh == Some(true) {
            self.seals.clear();
        }
        self.seals
            .retain(|kept| kept.credential_id != seal.credential_id);
        if self.seals.len() >= Limit::Seals.count() {
            return Err(Invalid::TooMany);
        }
        self.seals.push(seal);
        Ok(())
    }

    /// `GET`: the person's seals.
    ///
    /// # Errors
    /// [`Invalid`] for a bad body; the store's own failures.
    pub fn get(store: &mut dyn Store, name: &str) -> anyhow::Result<Value> {
        Ok(store.load(name)?.view())
    }

    /// `PUT`: check the body, add the seal, save.
    ///
    /// # Errors
    /// [`Invalid`] for a bad body; the store's own failures.
    pub fn save(store: &mut dyn Store, name: &str, body: &[u8]) -> anyhow::Result<Value> {
        let put: Put = serde_json::from_slice(body).map_err(|_| Invalid::NotJson)?;
        let mut book = store.load(name)?;
        book.put(put)?;
        store.save(name, &book)?;
        Ok(book.view())
    }

    /// `DELETE`: forget every seal of the person's.
    ///
    /// # Errors
    /// [`Invalid`] for a bad body; the store's own failures.
    pub fn forget(store: &mut dyn Store, name: &str) -> anyhow::Result<Value> {
        Ok(json!({ "deleted": store.remove(name)? }))
    }
}
