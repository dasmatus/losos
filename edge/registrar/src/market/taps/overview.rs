//! The models on offer, as the market lists them.

use super::super::{Market, MarketError};
use super::family_key;
use crate::inference::Inference;
use crate::meter;
use serde_json::{json, Value};

impl Market {
    /// The models this edge runs, as buyers paying on `network` see them,
    /// and the buyer's own meters, wallets and lending.
    ///
    /// # Errors
    /// No USDC escrow on this edge.
    pub async fn llm_overview(
        &self,
        inference: &Inference,
        lenders: &[(String, u16, u64)],
        tenant: &str,
        network: Option<&str>,
    ) -> Result<Value, MarketError> {
        let chain = self.tap_network(network)?;
        let models = inference
            .views(family_key(chain.network().family()), lenders)
            .await;
        let (meters, wallets) = self.taps_account(inference, tenant).await;
        let lending = self.lending(inference, lenders, tenant).await;
        Ok(json!({
            "network": chain.network().key(),
            "feeBps": self.opts.fee_bps,
            "models": models,
            "meters": meters,
            "wallets": wallets,
            "lending": lending,
            "noticeSecs": meter::NOTICE_SECS,
            "minSpendPerHour": meter::MIN_SPEND_PER_HOUR.to_string(),
            "maxSpendPerHour": meter::MAX_SPEND_PER_HOUR.to_string(),
        }))
    }
}
