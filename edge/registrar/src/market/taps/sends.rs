//! One pass over the taps, its second half: read the wallets that owe,
//! send the settles and closes that are due, and record what was sent.

use std::collections::BTreeMap;

use super::pass::Reads;
use super::{wallet_of, TapChain};
use crate::action::Action;
use crate::market::Market;
use crate::meter::{self, MeterState, WalletView, E6};
use crate::stablecoin::Family;

/// A tap, whether the call is a settle (else a close), and what was sent.
type SentCall = (String, bool, meter::Sent);

impl Market {
    /// Wallets with something to settle, read fresh so a settle never asks
    /// for more than the escrow holds.
    pub(super) async fn settle_views(
        &self,
        work: &meter::Taps,
    ) -> BTreeMap<(String, String), WalletView> {
        let mut views: BTreeMap<(String, String), WalletView> = BTreeMap::new();
        for m in work
            .meters
            .values()
            .filter(|m| m.state != MeterState::Lapsed)
        {
            let Some(w) = &m.wallet else { continue };
            let key = (m.network.clone(), w.clone());
            if views.contains_key(&key) {
                continue;
            }
            let owes = m
                .taps
                .iter()
                .filter_map(|t| work.taps.get(t))
                .any(|t| !t.done && t.accrued_e6 >= E6);
            if !owes {
                continue;
            }
            match self.wallet(&m.network, w, true).await {
                Ok(v) => {
                    views.insert(key, v);
                }
                Err(e) => {
                    tracing::warn!(target: Action::Market.target(), "reading wallet {w}: {e}");
                }
            }
        }
        views
    }

    /// Send what is due on every chain: settles first, then closes.
    pub(super) async fn send_due(
        &self,
        chain: &dyn TapChain,
        work: &meter::Taps,
        views: &BTreeMap<(String, String), WalletView>,
        reads: &Reads,
        now: u64,
    ) -> Vec<SentCall> {
        let usdc = &self.opts.usdc;
        let mut sent: Vec<(String, bool, meter::Sent)> = Vec::new();
        for c in &usdc.chains {
            let network = c.network.key;
            let (every, at) = match c.network.family {
                Family::Solana => (meter::SOLANA_SETTLE_EVERY_SECS, 0),
                Family::Evm => (meter::EVM_SETTLE_EVERY_SECS, meter::EVM_SETTLE_AT),
            };
            let by_wallet: BTreeMap<String, WalletView> = views
                .iter()
                .filter(|((n, _), _)| n == network)
                .map(|((_, w), v)| (w.clone(), *v))
                .collect();
            for d in meter::due(work, now, network, every, at, &by_wallet) {
                let replace = reads.stale_settles.contains(&d.tap);
                let Some(wallet) = wallet_of(work, &d.tap) else {
                    continue;
                };
                match chain
                    .settle(network, wallet, &d.tap, d.amount, replace)
                    .await
                {
                    Ok(tx) => {
                        tracing::info!(target: Action::Market.target(), "tap {}: settling {} as {tx}", d.tap, d.amount);
                        sent.push((
                            d.tap.clone(),
                            true,
                            meter::Sent {
                                amount: d.amount,
                                tx,
                                sent_at: now,
                            },
                        ));
                    }
                    Err(e) => {
                        tracing::warn!(target: Action::Market.target(), "tap {}: settle of {}: {e}", d.tap, d.amount);
                    }
                }
            }
            let answering = self.answering_taps(work);
            for tap in meter::to_close(work, network)
                .into_iter()
                .filter(|t| !answering.contains(t))
            {
                let replace = reads.stale_closes.contains(&tap);
                let Some(wallet) = wallet_of(work, &tap) else {
                    continue;
                };
                match chain.close(network, wallet, &tap, replace).await {
                    Ok(tx) => {
                        tracing::info!(target: Action::Market.target(), "tap {tap}: closing as {tx}");
                        sent.push((
                            tap.clone(),
                            false,
                            meter::Sent {
                                amount: 0,
                                tx,
                                sent_at: now,
                            },
                        ));
                    }
                    Err(e) => {
                        tracing::warn!(target: Action::Market.target(), "tap {tap}: close: {e}");
                    }
                }
            }
        }
        sent
    }

    /// Note on each tap the call just sent for it.
    pub(super) async fn record_sent(&self, sent: Vec<SentCall>) {
        if sent.is_empty() {
            return;
        }
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        for (id, settle, s) in sent {
            if let Some(t) = next.taps.taps.get_mut(&id) {
                if settle {
                    t.settle = Some(s);
                } else {
                    t.close = Some(s);
                }
            }
        }
        if let Err(e) = self.commit(&mut state, next).await {
            tracing::error!(target: Action::Market.target(), "could not record sent tap calls: {e}");
        }
    }
}
