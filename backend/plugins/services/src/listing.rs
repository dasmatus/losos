//! The answer: every app and service with how it stands now.

use crate::{Deployed, Docker, Stacks};
use alloc::{collections::BTreeMap, vec::Vec};
use serde_json::{json, Value};

/// The rows of `GET /api/services`.
#[derive(Debug, Clone, PartialEq)]
pub struct Listing(Vec<Value>);

impl Listing {
    /// Ask each account's Docker once, and only the ones something runs as.
    #[must_use]
    pub fn of(found: &[Deployed], docker: &impl Docker) -> Self {
        let mut accounts: BTreeMap<&str, Option<Stacks>> = BTreeMap::new();
        let mut rows = Vec::with_capacity(found.len());
        for deployed in found {
            let stacks = accounts
                .entry(deployed.account())
                .or_insert_with_key(|account| docker.stacks(account));
            rows.push(deployed.row(stacks.as_ref()));
        }
        Self(rows)
    }

    #[must_use]
    pub fn json(self) -> Value {
        json!({ "services": self.0 })
    }
}
