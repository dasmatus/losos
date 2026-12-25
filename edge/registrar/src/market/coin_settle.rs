//! Reading what reached each coin order's address and settling it against
//! its quote. Recording the outcome is `coin_paid.rs`.

use super::{now_secs, CoinKey, CoinPayment, Market, MarketError, OrderStatus};
use crate::action::Action;
use crate::coins::{Coin, Quote, Received, Settlement};

/// What a pass found for one order.
#[derive(losos_fields::Fields)]
#[fields(parts, build)]
pub(super) struct Found {
    id: String,
    settlement: Settlement,
    txs: Vec<String>,
    network: Option<String>,
    first_seen: std::collections::BTreeMap<String, u64>,
}

impl Market {
    /// Read the payments of `ids` and record how each now stands.
    pub(super) async fn settle_coins_of(&self, ids: &[String]) {
        let now = now_secs();
        // With each order, the seller's key for its coin: Monero reads
        // through the seller's own view-only wallet.
        let work: Vec<(String, CoinPayment, Option<CoinKey>)> = {
            let state = self.state.lock().await;
            ids.iter()
                .filter_map(|id| state.orders.get(id))
                .filter(|o| o.status != OrderStatus::Paid)
                .filter_map(|o| {
                    let c = o.coin.clone()?;
                    let key = state
                        .coin_sellers
                        .get(&o.seller)
                        .and_then(|s| s.keys.get(c.quote.coin().key()))
                        .cloned();
                    Some((o.id.clone(), c, key))
                })
                .collect()
        };
        let mut found = Vec::new();
        // Which chain the node follows names the network a paid order shows,
        // for the explorer link: `bitcoin` on mainnet, `bitcoin-signet` and
        // so on elsewhere.
        let mut btc_network: Option<String> = None;
        // Zcash: one scan for every order the edge waits on, whichever of
        // them were asked about, so each server's memory keeps them all.
        let zec_scan = match self.zec.as_ref() {
            Some(zec) if work.iter().any(|(_, c, _)| c.quote.coin() == Coin::Zec) => {
                Some(zec.scan(self.zec_watches().await, now).await)
            }
            _ => None,
        };
        for (id, c, key) in work {
            let Some(received) = self
                .coin_received(&id, &c, key.as_ref(), zec_scan.as_ref())
                .await
            else {
                continue;
            };
            let received: Vec<Received> = match received {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!(
                        target: Action::Market.target(),
                        "could not read the payments of order {id}: {e}",
                    );
                    continue;
                }
            };
            let fresh = if now > c.quote.pay_before() {
                match self.coin_price(c.quote.coin(), now).await {
                    Some(p) => Quote::new(c.quote.coin(), c.quote.usd_cents(), p, now),
                    None => None,
                }
            } else {
                None
            };
            let settlement = Settlement::of(&c.quote, &received, fresh.as_ref());
            let mut first_seen = c.first_seen.clone();
            if c.quote.coin() == Coin::Zec {
                for r in &received {
                    first_seen.entry(r.tx().clone()).or_insert(r.first_seen());
                }
            }
            let txs: Vec<String> = received.into_iter().map(Received::into_tx).collect();
            let network = match c.quote.coin() {
                Coin::Btc if settlement.is_paid() => self.btc_network(&mut btc_network).await,
                _ => None,
            };
            found.push(Found {
                id,
                settlement,
                txs,
                network,
                first_seen,
            });
        }
        self.record_settlements(found, now).await;
    }

    /// What reached order `id`'s address, or `None` for a Zcash order older
    /// than a scan reads back, which keeps the state it last had.
    async fn coin_received(
        &self,
        id: &str,
        payment: &CoinPayment,
        key: Option<&CoinKey>,
        zec_scan: Option<&Result<crate::zcash::Agreed, MarketError>>,
    ) -> Option<Result<Vec<Received>, MarketError>> {
        Some(match payment.quote.coin() {
            // Only payments the node saw from the moment the address was
            // the order's count.
            Coin::Btc => match self.opts.btc.as_ref() {
                Some(btc) => crate::bitcoin::Node::new(btc)
                    .received(&payment.address)
                    .await
                    .map(|r| {
                        r.into_iter()
                            .filter(|r| r.first_seen() >= payment.issued)
                            .collect()
                    }),
                None => Err(MarketError::Unconfigured),
            },
            // The wallet filters by block height; see `issued_height`.
            Coin::Xmr => match (self.opts.xmr.as_ref(), key.and_then(CoinKey::watch)) {
                (Some(xmr), Some(watch)) => {
                    crate::monero::Node::new(xmr)
                        .received(&watch, payment.index, payment.issued_height.unwrap_or(0))
                        .await
                }
                _ => Err(MarketError::Unconfigured),
            },
            // What two operators' servers agree on, with the time the
            // edge first saw each payment kept from earlier passes.
            Coin::Zec => match zec_scan {
                Some(Ok(agreed)) => {
                    let since = payment.issued_height.unwrap_or(0);
                    if since.saturating_add(crate::zcash::MAX_SCAN_BLOCKS)
                        < agreed.tip().saturating_add(crate::zcash::RESCAN_DEPTH)
                    {
                        // Older than a pass reads back: it keeps the
                        // state it last had.
                        return None;
                    }
                    let mut got = agreed.received().get(id).cloned().unwrap_or_default();
                    for r in &mut got {
                        if let Some(t) = payment.first_seen.get(r.tx()) {
                            r.set_first_seen(r.first_seen().min(*t));
                        }
                    }
                    Ok(got)
                }
                Some(Err(e)) => Err(e.clone()),
                None => Err(MarketError::Unconfigured),
            },
            _ => Err(MarketError::Unconfigured),
        })
    }

    /// The paid network's name for Bitcoin, asked of the node once a pass.
    async fn btc_network(&self, cache: &mut Option<String>) -> Option<String> {
        if cache.is_none() {
            let chain = match self.opts.btc.as_ref() {
                Some(btc) => crate::bitcoin::Node::new(btc).chain().await.ok(),
                None => None,
            };
            *cache = Some(match chain.as_deref() {
                None | Some("main") => "bitcoin".to_string(),
                Some(other) => format!("bitcoin-{other}"),
            });
        }
        cache.clone()
    }
}
