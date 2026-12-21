//! What the market sells, as typed plans.
//!
//! Each [`Kind`] has one [`Plan`]: the unit it is priced in, how the
//! platform's cut is taken, how long a paid order lasts, and what it grants.
//! Pricing and the entitlement both read the plan, so a rule changed here
//! changes everywhere at once.
//!
//! Sellers still set their own price per unit on a listing; a plan is the
//! shape of the product, not its price.

use crate::market::{Kind, MAX_FEE_BPS};

/// How the platform's cut of a sale is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeeRule {
    /// The operator's rate (`--market-fee-bps`), never above [`MAX_FEE_BPS`].
    Operator,
    /// A fixed rate, whatever the operator set.
    Fixed(u32),
}

/// What a paid order of a plan grants its buyer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grant {
    /// GiB of the mesh's Hivemind pooled storage over the Swarm overlay network.
    StorageGib,
    /// vCPU-hours on the seller's node inside its compute window. A ledger
    /// credit only.
    ComputeVcpuHours,
    /// Replicas of one virtual machine on the seller's node.
    MachineReplicas,
}

/// One product of the market.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub kind: Kind,
    /// The unit a listing is priced and sized in.
    pub unit: &'static str,
    pub fee: FeeRule,
    /// How long a paid order lasts, from the moment it is paid.
    pub term_secs: u64,
    pub grants: Grant,
}

const MONTH_SECS: u64 = 30 * 24 * 3600;

/// Every plan, one per [`Kind`].
pub const PLANS: [Plan; 3] = [
    Plan {
        kind: Kind::Storage,
        unit: "GiB-month",
        fee: FeeRule::Operator,
        term_secs: MONTH_SECS,
        grants: Grant::StorageGib,
    },
    Plan {
        kind: Kind::Compute,
        unit: "vCPU-hour",
        fee: FeeRule::Operator,
        // Priced per vCPU-hour but sold as a one-month rental: the units are
        // the size of the grant, the month its lifetime.
        term_secs: MONTH_SECS,
        grants: Grant::ComputeVcpuHours,
    },
    Plan {
        kind: Kind::Vm,
        unit: "replica-month",
        // Split half and half with the hosting box's owner.
        fee: FeeRule::Fixed(crate::vms::VM_FEE_BPS),
        term_secs: MONTH_SECS,
        grants: Grant::MachineReplicas,
    },
];

/// The plan of `kind`.
#[must_use]
pub const fn plan(kind: Kind) -> &'static Plan {
    match kind {
        Kind::Storage => &PLANS[0],
        Kind::Compute => &PLANS[1],
        Kind::Vm => &PLANS[2],
    }
}

impl Plan {
    /// The platform's cut in basis points when the operator's rate is
    /// `operator_bps`.
    #[must_use]
    pub const fn fee_bps(&self, operator_bps: u32) -> u32 {
        match self.fee {
            FeeRule::Operator => {
                if operator_bps > MAX_FEE_BPS {
                    MAX_FEE_BPS
                } else {
                    operator_bps
                }
            }
            FeeRule::Fixed(bps) => bps,
        }
    }

    /// When an order paid at `paid_at` lapses.
    #[must_use]
    pub const fn expiry(&self, paid_at: u64) -> u64 {
        paid_at + self.term_secs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_its_own_plan() {
        for kind in [Kind::Storage, Kind::Compute, Kind::Vm] {
            assert_eq!(plan(kind).kind, kind);
        }
        assert_eq!(PLANS.len(), 3);
    }

    #[test]
    fn the_operator_rate_applies_except_to_machines() {
        assert_eq!(plan(Kind::Storage).fee_bps(400), 400);
        assert_eq!(plan(Kind::Compute).fee_bps(250), 250);
        assert_eq!(plan(Kind::Vm).fee_bps(400), 5_000);
        assert_eq!(plan(Kind::Vm).fee_bps(0), 5_000);
        assert_eq!(plan(Kind::Storage).fee_bps(9_000), MAX_FEE_BPS);
    }

    #[test]
    fn a_paid_order_lasts_a_month() {
        for p in &PLANS {
            assert_eq!(p.expiry(1_000), 1_000 + 30 * 24 * 3600);
        }
    }
}
