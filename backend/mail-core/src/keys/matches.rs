//! The keys found for one address, best first.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use serde::{Deserialize, Serialize};

use super::KeyFacts;

/// Where a key was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    /// A person on this box.
    Box,
    /// A card in the person's LosOS Contacts.
    Contacts,
    /// The `Autocrypt:` header of mail the person read.
    Autocrypt,
    /// The recipient's own Web Key Directory.
    Wkd,
    /// The keyserver.
    Keyserver,
}

/// A key the composer or the reader may use, and where it came from.
#[derive(Debug, Clone, Serialize, losos_fields::Fields)]
#[fields(get(fingerprint), copy(source))]
#[serde(rename_all = "camelCase")]
pub struct Found {
    source: Source,
    fingerprint: String,
    user_ids: Vec<String>,
    created: i64,
    public_key: String,
}

impl Found {
    /// The key `facts` is about, armoured for the browser.
    #[must_use]
    pub fn new(source: Source, facts: &KeyFacts, armored: String) -> Found {
        Found {
            source,
            fingerprint: facts.fingerprint().clone(),
            user_ids: facts.user_ids().clone(),
            created: facts.created(),
            public_key: armored,
        }
    }
}

/// The keys found so far for one address, each once.
#[derive(Debug, Clone)]
pub struct Matches {
    email: String,
    found: Vec<Found>,
}

impl Matches {
    #[must_use]
    pub fn of(email: &str) -> Matches {
        Matches {
            email: email.to_string(),
            found: Vec::new(),
        }
    }

    /// Take a key, when it is new here and names the address. An Autocrypt
    /// key need not name it: the header said whose it is.
    pub fn add(&mut self, source: Source, facts: &KeyFacts, armored: impl FnOnce() -> String) {
        let named = source == Source::Autocrypt || facts.names(&self.email);
        let known = |f: &Found| f.fingerprint == *facts.fingerprint();
        if named && !self.found.iter().any(known) {
            self.found.push(Found::new(source, facts, armored()));
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.found.is_empty()
    }

    #[must_use]
    pub fn into_found(self) -> Vec<Found> {
        self.found
    }
}
