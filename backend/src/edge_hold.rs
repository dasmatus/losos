//! A custom domain's hold against the gateways this box disabled. A scan
//! lists only the edges that answered it, so one that was caught tampering
//! and stays silent is known by the ledger alone.

use crate::edge::{Bans, EdgePath, Ledger};
use std::path::Path;

impl Ledger {
    /// [`Ledger::banning_held`] on the ledger as last written to `file`: a
    /// scan holds the one in memory for as long as it probes.
    #[must_use]
    pub(crate) fn bans(file: &Path, bans: Bans, hold: Option<&EdgePath>) -> Bans {
        std::fs::read(file)
            .ok()
            .and_then(|text| serde_json::from_slice::<Self>(&text).ok())
            .unwrap_or_default()
            .banning_held(bans, hold)
    }

    /// `bans`, with the held edge among them when this box disabled it: the
    /// box leaves it as it leaves a banned one, instead of dialling on.
    #[must_use]
    pub(crate) fn banning_held(&self, mut bans: Bans, hold: Option<&EdgePath>) -> Bans {
        let plain = |url: &str| url.trim_end_matches('/').to_string();
        let disabled = |held: &&EdgePath| {
            let gateways = self.disabled.iter();
            gateways
                .map(|d| plain(&d.url))
                .any(|d| d == plain(&held.url))
        };
        bans.edges
            .extend(hold.filter(disabled).map(|held| held.url.clone()));
        bans
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edge::{EdgeStatus, PathRule};
    use serde_json::json;

    #[test]
    fn a_disabled_gateway_that_does_not_answer_is_not_dialled() {
        let ledger: Ledger = serde_json::from_value(json!({ "disabled": [{
            "url": "https://one.example", "ekId": "ek", "fingerprint": "f",
            "code": "tainted", "reason": "its image is not a published one", "since": 1,
        }] }))
        .unwrap();
        let env = |name: &str| {
            format!("LOSOS_EDGE_PATH_URL=https://{name}.example\nLOSOS_EDGE_PATH_TUNNEL={name}.example:2333\n")
        };
        for (name, stays) in [("one", false), ("two", true)] {
            let held = crate::edge::path_from_env(&env(name)).unwrap();
            let bans = ledger.banning_held(Bans::default(), Some(&held));
            let mut status = EdgeStatus::found(Vec::new(), true, None);
            status.route(&PathRule {
                hold: Some(&held),
                bans: Some(&bans),
                ..PathRule::default()
            });
            assert_eq!(status.path.is_some(), stays, "{name}");
            assert_eq!(status.held.is_some(), stays, "{name}");
        }
        assert_eq!(ledger.banning_held(Bans::default(), None), Bans::default());
    }
}
