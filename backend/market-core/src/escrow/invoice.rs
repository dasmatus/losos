//! Whether an invoice names this box's own escrow keys.

use serde_json::Value;

use super::Keys;

impl Keys {
    /// Whether an invoice names this box's own keys as the buyer's box: a
    /// deposit naming another key lets whoever holds it agree in our place.
    ///
    /// # Errors
    /// The chain whose invoice names another key.
    pub fn check_invoice(&self, invoice: &Value) -> anyhow::Result<()> {
        for chain in invoice["chains"].as_array().into_iter().flatten() {
            let Some(named) = chain["buyer_box"].as_str() else {
                continue;
            };
            let solana = chain["network"]
                .as_str()
                .is_some_and(|n| n.starts_with("solana"));
            let mine = self.address_of(solana);
            let same = if solana {
                named == mine
            } else {
                named.eq_ignore_ascii_case(&mine)
            };
            if !same {
                anyhow::bail!(
                    "the edge's invoice names another key than this box's for its escrow on {}",
                    chain["network"].as_str().unwrap_or("a network")
                );
            }
        }
        Ok(())
    }
}
