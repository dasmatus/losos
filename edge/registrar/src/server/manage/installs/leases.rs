//! The addresses that installers fetch their settings from. Each is random,
//! handed to one accepted PC, and stands for half an hour.

use std::collections::HashMap;

use losos_gateway_core::installs::Mac;
use losos_people_core::random::{NoRandom, Random as _};

use super::super::staff::System;
use crate::identity::to_hex;

/// One address: when it was made, for which PC, the box whose settings it
/// hands out, and whether it did.
struct Made {
    at: u64,
    lease: Address,
}

/// What an address stands for.
#[derive(Clone, losos_fields::Fields)]
#[fields(get, new)]
pub(super) struct Address {
    mac: Mac,
    from: String,
    took: bool,
}

/// The addresses that stand, by their random part.
#[derive(Default)]
pub(super) struct Leases(HashMap<String, Made>);

/// The limits of an address.
enum Limit {
    Seconds = 30 * 60,
}

impl Leases {
    /// A new address for `mac`, for the settings of the box `from`.
    pub(super) fn make(&mut self, mac: &Mac, from: &str, now: u64) -> Result<String, NoRandom> {
        self.0
            .retain(|_, made| now.saturating_sub(made.at) <= Limit::Seconds as u64);
        let mut bytes = [0_u8; 32];
        System.fill(&mut bytes)?;
        let token = to_hex(&bytes);
        let lease = Address::new(mac.clone(), from.to_string(), false);
        self.0.insert(token.clone(), Made { at: now, lease });
        Ok(token)
    }

    /// What `token` stands for, while it stands.
    pub(super) fn find(&self, token: &str, now: u64) -> Option<Address> {
        let made = self.0.get(token)?;
        (now.saturating_sub(made.at) <= Limit::Seconds as u64).then(|| made.lease.clone())
    }

    /// The settings went out, so an installer whose answer was lost on the
    /// way may ask again.
    pub(super) fn took(&mut self, token: &str) {
        if let Some(made) = self.0.get_mut(token) {
            made.lease.took = true;
        }
    }
}
