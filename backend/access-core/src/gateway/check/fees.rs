//! The fees a gateway's settings must name.

use alloc::{collections::BTreeMap, format, string::String};

use serde::{Deserialize, Serialize};

use super::Refusal;
use crate::gateway::passport::Payout;

/// Whose share of a sale it is. A gateway whose settings say anything else
/// than [`FeeShare::basis_points`] is not trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeeShare {
    Losos,
    /// The gateway's owner.
    Owner,
}

impl FeeShare {
    /// 2% to LosOS, 2% to the gateway's owner.
    #[must_use]
    pub const fn basis_points(self) -> u32 {
        match self {
            FeeShare::Losos | FeeShare::Owner => 200,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(losos_bps, owner_bps), edit(losos), build)]
#[serde(deny_unknown_fields)]
pub struct Fees {
    losos_bps: u32,
    owner_bps: u32,
    /// Network to LosOS's payout address there, as the box ships them.
    losos: BTreeMap<String, String>,
}

impl Fees {
    /// The fee settings against what the box ships: `owner` is where the
    /// passport says the owner is paid, `ours` LosOS's own addresses.
    ///
    /// # Errors
    /// Why the gateway is not trusted.
    pub fn check(
        &self,
        owner: &BTreeMap<String, String>,
        ours: &BTreeMap<String, String>,
    ) -> Result<(), Refusal> {
        if ours.is_empty() {
            return Err(Refusal::NoPayouts);
        }
        let (losos_bps, owner_bps) = (
            FeeShare::Losos.basis_points(),
            FeeShare::Owner.basis_points(),
        );
        if self.losos_bps != losos_bps || self.owner_bps != owner_bps {
            return Err(Refusal::Payout(format!(
                "the split is {}/{} basis points, not {losos_bps}/{owner_bps}",
                self.losos_bps, self.owner_bps
            )));
        }
        for (network, address) in ours {
            let Some(named) = self.losos.get(network) else {
                return Err(Refusal::Payout(format!(
                    "LosOS's address on {network} is missing"
                )));
            };
            let compared = |address| Payout::new(network, address).normalized();
            if compared(named) != compared(address) {
                return Err(Refusal::Payout(format!(
                    "LosOS's address on {network} is {named}, not {address}"
                )));
            }
        }
        if let Some(extra) = self.losos.keys().find(|name| !ours.contains_key(*name)) {
            return Err(Refusal::Payout(format!(
                "{extra} is not a network LosOS is paid on"
            )));
        }
        if let Some(extra) = owner.keys().find(|name| !ours.contains_key(*name)) {
            return Err(Refusal::Payout(format!(
                "the owner is paid on {extra}, where LosOS is not"
            )));
        }
        Ok(())
    }
}
