//! Which of the edge's decisions this box agrees to.

use ed25519_dalek::Signer as _;
use serde_json::{json, Value};

use super::{Base58, Decision, EvmDecision, Hex, Keys, Mine};

impl Keys {
    /// The body of `/market/escrow/sign` for one decision the edge listed.
    ///
    /// # Errors
    /// A sentence for the journal: a decision that is not well formed, or one
    /// that would move money against this box's owner.
    pub fn sign(&self, decision: &Value, mine: &Mine) -> anyhow::Result<Value> {
        let field = |key: &str| decision[key].as_str();
        let network = field("network")
            .filter(|n| {
                !n.is_empty()
                    && n.len() <= 32
                    && n.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            })
            .ok_or_else(|| anyhow::anyhow!("the decision names no network"))?;
        let refund: u64 = field("refund")
            .and_then(|r| r.parse().ok())
            .ok_or_else(|| anyhow::anyhow!("the decision names no refund"))?;
        let gross: u64 = field("gross")
            .and_then(|r| r.parse().ok())
            .filter(|g| *g > 0)
            .ok_or_else(|| anyhow::anyhow!("the decision names no gross"))?;
        if refund > gross {
            anyhow::bail!("the decision gives back more than was paid");
        }
        let order = field("orderId");
        // Who the decision pays, by the money, not by what the edge says.
        let allowed = match order {
            Some(id) if refund == 0 => mine.sales().iter().any(|s| s == id),
            Some(id) => mine.purchases().iter().any(|p| p == id),
            // A payment no order took only ever goes back whole.
            None => refund == gross,
        };
        if !allowed {
            anyhow::bail!(
                "the edge asked this box to agree to a move that does not pay its owner ({network}, order {}, refund {refund})",
                order.unwrap_or("none")
            );
        }
        if decision["family"] == "solana" {
            let account = field("account")
                .ok_or_else(|| anyhow::anyhow!("the decision names no deposit account"))?;
            let key = Base58::key(account)
                .ok_or_else(|| anyhow::anyhow!("the deposit account is not a Solana key"))?;
            let signature = self.solana().sign(&Decision::solana(&key, refund));
            Ok(json!({
                "network": network,
                "account": account,
                "refund": refund,
                "signature": Base58::encode(&signature.to_bytes()),
            }))
        } else {
            let chain_id = decision["chainId"]
                .as_u64()
                .ok_or_else(|| anyhow::anyhow!("the decision names no chain"))?;
            let escrow: [u8; 20] = field("escrow")
                .and_then(Hex::decode)
                .and_then(|b| b.try_into().ok())
                .ok_or_else(|| anyhow::anyhow!("the decision names no escrow contract"))?;
            let deposit = decision["deposit"]
                .as_u64()
                .ok_or_else(|| anyhow::anyhow!("the decision names no deposit"))?;
            let signature = self.sign_evm(
                &EvmDecision::build()
                    .chain_id(chain_id)
                    .escrow(escrow)
                    .deposit(deposit)
                    .refund(refund)
                    .done()
                    .digest(),
            );
            Ok(json!({
                "network": network,
                "deposit": deposit,
                "refund": refund,
                "signature": signature,
            }))
        }
    }
}
