//! The gateways this box will not use again. One that proves it was tampered
//! with is disabled for good, by its URL, its TPM and its owner's key.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use losos_edge_path::{Bans, EdgePath, Gateway};
use serde::{Deserialize, Serialize};

/// One gateway this box will not use again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(ek_id, fingerprint), build)]
#[serde(rename_all = "camelCase")]
pub struct DisabledGateway {
    url: String,
    /// The TPM's endorsement key name (losos-access's `Introduced::ek_id`).
    ek_id: String,
    /// The owner's `OpenPGP` fingerprint.
    fingerprint: String,
    code: String,
    reason: String,
    since: u64,
}

/// The disabled gateways, as `/var/lib/losos/gateways.json` keeps them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit, new)]
pub struct Ledger {
    #[serde(default)]
    disabled: Vec<DisabledGateway>,
}

impl Ledger {
    /// The entry that disables `url`, or the TPM or owner key a gateway at
    /// another URL presents.
    #[must_use]
    pub fn find(
        &self,
        url: &str,
        ek_id: Option<&str>,
        fingerprint: Option<&str>,
    ) -> Option<&DisabledGateway> {
        self.disabled.iter().find(|entry| {
            entry.url == url
                || ek_id.is_some_and(|ek_id| ek_id == entry.ek_id)
                || fingerprint.is_some_and(|key| key.eq_ignore_ascii_case(&entry.fingerprint))
        })
    }

    /// `bans`, with the edge a custom domain holds the box to among them when
    /// this box disabled it: the box leaves it as it leaves a banned one. A
    /// scan lists only the edges that answered, so one that was caught
    /// tampering and stays silent is known by the ledger alone.
    #[must_use]
    pub fn banning_held(&self, mut bans: Bans, hold: Option<&EdgePath>) -> Bans {
        let plain = |url: &str| url.trim_end_matches('/').to_string();
        let disabled = |held: &&EdgePath| {
            let gateways = self.disabled.iter();
            gateways
                .map(|entry| plain(&entry.url))
                .any(|url| url == plain(held.url()))
        };
        bans.edges_mut()
            .extend(hold.filter(disabled).map(|held| held.url().clone()));
        bans
    }
}

impl From<&DisabledGateway> for Gateway {
    fn from(entry: &DisabledGateway) -> Self {
        Gateway::Disabled {
            code: entry.code.clone(),
            reason: entry.reason.clone(),
            since: entry.since,
        }
    }
}
