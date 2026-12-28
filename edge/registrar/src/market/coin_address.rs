//! The address a coin order is paid to: the next one derived from the
//! seller's key that no other order holds, on a node of the edge's network.

use super::{CoinKey, Market, MarketError, Mode};

/// The address, its index, when it was issued and the height payments count from.
type Issued = (String, u32, u64, Option<u64>);

impl Market {
    /// A Monero subaddress of the seller's view-only wallet.
    pub(super) async fn xmr_address(&self, key: &CoinKey, now: u64) -> Result<Issued, MarketError> {
        let xmr = self.opts.xmr.as_ref().ok_or(MarketError::Unconfigured)?;
        let node = crate::monero::Node::new(xmr);
        let watch = key
            .watch()
            .ok_or(MarketError::Conflict("the seller does not take that coin"))?;
        let seller = crate::monero::MoneroAddress::parse_address(watch.address())
            .map_err(|_| MarketError::Conflict("the seller does not take that coin"))?;
        let test = self.mode == Mode::Test;
        let height = Self::xmr_net_fits(&node, &seller, test).await?;
        let used = self.coin_addresses().await;
        let mut index = key.next.max(1);
        let address = loop {
            let a = node.subaddress(&watch, index).await?;
            if !used.contains(&a) {
                break a;
            }
            index = index.checked_add(1).ok_or(MarketError::Conflict(
                "the seller's key has no addresses left",
            ))?;
        };
        Ok((address, index, now, Some(height)))
    }

    /// A Zcash Orchard address of the seller's incoming viewing key.
    pub(super) async fn zec_address(&self, key: &CoinKey, now: u64) -> Result<Issued, MarketError> {
        let zec = self.zec.as_ref().ok_or(MarketError::Unconfigured)?;
        let vk = key
            .zec_key()
            .ok_or(MarketError::Conflict("the seller does not take that coin"))?;
        let test = self.mode == Mode::Test;
        let tip = Self::zec_net_fits(zec, &vk, test).await?;
        let used = self.coin_addresses().await;
        let mut index = key.next;
        let address = loop {
            let a = vk.order_address(index);
            if !used.contains(&a) {
                break a;
            }
            index = index.checked_add(1).ok_or(MarketError::Conflict(
                "the seller's key has no addresses left",
            ))?;
        };
        // Payments count from the first block after the best one
        // now: anything older reached the address before it was
        // this order's.
        Ok((address, index, now, Some(tip.saturating_add(1))))
    }

    /// A Bitcoin address of the seller's descriptor, watched for `order_id`.
    pub(super) async fn btc_address(
        &self,
        key: &CoinKey,
        order_id: &str,
        now: u64,
    ) -> Result<Issued, MarketError> {
        let used = self.coin_addresses().await;
        let btc = self.opts.btc.as_ref().ok_or(MarketError::Unconfigured)?;
        let node = crate::bitcoin::Node::new(btc);
        let test = self.mode == Mode::Test;
        Self::btc_chain_fits(&node, test).await?;
        let mut index = key.next;
        let address = loop {
            let a = node.derive(&key.descriptor, index).await?;
            if !used.contains(&a) {
                break a;
            }
            index = index.checked_add(1).ok_or(MarketError::Conflict(
                "the seller's key has no addresses left",
            ))?;
        };
        node.watch(&address, order_id).await?;
        Ok((address, index, now, None))
    }
}
