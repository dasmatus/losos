//! The gateway's settings file: the owner's passport, the fees, and what
//! they chose for the edge itself.

use alloc::{format, string::String};

use serde::{Deserialize, Serialize};

use super::Fees;

/// The gateway's settings file, measured into PCR 15 before anything else
/// on the gateway runs. The box hashes the exact text it is sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set(edge), edit(edge), take(edge), build)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    version: u32,
    passport: PassportFields,
    fees: Fees,
    /// The edge's own settings, chosen by its owner rather than baked into
    /// the published image. Absent in a file written before they existed,
    /// and never written when empty, so such a file keeps its bytes and its
    /// PCR 15 value.
    #[serde(default, skip_serializing_if = "EdgeSettings::is_empty")]
    edge: EdgeSettings,
}

/// The owner's settings for the edge itself. Every field is optional: one
/// left out keeps the published image's default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, with)]
#[serde(deny_unknown_fields)]
pub struct EdgeSettings {
    /// How long a box may stay silent before its routes go, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    heartbeat_ttl_secs: Option<u64>,
    /// How often the edge re-checks its routes, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reconcile_interval_secs: Option<u64>,
    #[serde(default, skip_serializing_if = "MarketSettings::is_empty")]
    market: MarketSettings,
}

/// The owner's market settings on this edge.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, with(fee_bps, currency, direct_pay), parts)]
#[serde(deny_unknown_fields)]
pub struct MarketSettings {
    /// The operator's fee on a market order, in basis points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fee_bps: Option<u32>,
    /// The most a coin payment's network fee may be, in basis points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    coin_fee_limit_bps: Option<u32>,
    /// How long a box may be offline before its buyers are refunded, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offline_refund_after_secs: Option<u64>,
    /// The market's currency, lower-case ISO 4217.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    currency: Option<String>,
    /// Pay sellers directly instead of through the platform.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    direct_pay: Option<bool>,
}

impl MarketSettings {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl EdgeSettings {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Refuse a value the edge could not run with, in a sentence.
    ///
    /// # Errors
    /// Why the gateway is not trusted.
    pub fn validate(&self) -> Result<(), String> {
        let within = |name: &str, v: Option<u64>, lo: u64, hi: u64| match v {
            Some(v) if !(lo..=hi).contains(&v) => {
                Err(format!("{name} must be between {lo} and {hi} seconds"))
            }
            _ => Ok(()),
        };
        within("the heartbeat timeout", self.heartbeat_ttl_secs, 10, 86_400)?;
        within(
            "the reconcile interval",
            self.reconcile_interval_secs,
            5,
            3_600,
        )?;
        let m = &self.market;
        if m.fee_bps.is_some_and(|f| f > 1_000) {
            return Err("the market fee must be at most 1000 basis points (10%)".into());
        }
        if m.coin_fee_limit_bps.is_some_and(|f| f > 10_000) {
            return Err("the coin fee limit must be at most 10000 basis points".into());
        }
        within(
            "the offline refund delay",
            m.offline_refund_after_secs,
            3_600,
            30 * 86_400,
        )?;
        if let Some(c) = &m.currency {
            if c.len() != 3 || !c.bytes().all(|b| b.is_ascii_lowercase()) {
                return Err("the currency is three lower-case letters, such as eur or usd".into());
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, take(key), build)]
#[serde(deny_unknown_fields)]
pub struct PassportFields {
    /// The statement's exact text ([`Statement::render`]).
    statement: String,
    /// The owner's armored detached signature over it.
    signature: String,
    /// The owner's armored public key.
    key: String,
}
