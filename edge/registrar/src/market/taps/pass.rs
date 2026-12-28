//! One pass over the taps, its first half: tidy the meters, read each
//! open tap back from the chain, and apply what it shows to the ledger.

use std::sync::Arc;

use super::{wallet_of, TapChain, SOLANA_RESEND_SECS, TAP_CHECK_SECS};
use crate::action::Action;
use crate::market::{now_secs, Market};
use crate::meter::{self, ChainTap};
use crate::stablecoin::Family;

/// What a pass read from the chain: each tap as it stands, and the settles
/// and closes sent long enough ago to be sent again.
#[derive(Default, losos_fields::Fields)]
#[fields(get(stale_settles, stale_closes))]
pub(super) struct Reads {
    seen: Vec<(String, Option<ChainTap>)>,
    stale_settles: Vec<String>,
    stale_closes: Vec<String>,
}

impl Market {
    /// Follow the taps once: record settles and closes the escrow shows,
    /// notice taps a wallet closed, close the taps of ended meters, settle
    /// what is due, and finish meters with nothing left to bill.
    pub async fn taps_pass(&self) {
        let now = now_secs();
        let snapshot = self.tidied_taps(now).await;
        if snapshot.taps().values().all(|t| t.done() || !t.opened()) {
            return;
        }
        let _one_pass = self.escrow_lock.lock().await;
        let chain = Arc::clone(self.tap_chain());
        let reads = self.read_taps(chain.as_ref(), &snapshot, now).await;
        let Some(work) = self.apply_reads(&reads, now).await else {
            return;
        };
        let views = self.settle_views(&work).await;
        let sent = self
            .send_due(chain.as_ref(), &work, &views, &reads, now)
            .await;
        self.record_sent(sent).await;
    }

    /// The ledger's taps, after dropping what has run its course.
    async fn tidied_taps(&self, now: u64) -> meter::Taps {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        if !meter::tidy(&mut next.taps, now).is_empty() {
            if let Err(e) = self.commit(&mut state, next).await {
                tracing::error!(target: Action::Market.target(), "could not tidy meters: {e}");
            }
        }
        state.taps.clone()
    }

    /// Read every open tap no answer is running on back from the chain.
    async fn read_taps(&self, chain: &dyn TapChain, snapshot: &meter::Taps, now: u64) -> Reads {
        let usdc = &self.opts.usdc;
        let mut reads = Reads::default();
        let answering = self.answering_taps(snapshot);
        for tap in snapshot
            .taps()
            .values()
            .filter(|t| t.opened() && !t.done() && !answering.contains(t.id()))
        {
            let resend = match usdc.chain(tap.network()).map(|c| c.network().family()) {
                Some(Family::Solana) => SOLANA_RESEND_SECS,
                _ => meter::RESEND_SECS,
            };
            let following = tap.settle().is_some() || tap.close().is_some();
            let due_check = {
                let checked = self
                    .taps_live
                    .checked
                    .lock()
                    .map(|c| c.get(tap.id()).copied());
                checked
                    .ok()
                    .flatten()
                    .is_none_or(|at| now.saturating_sub(at) >= TAP_CHECK_SECS)
            };
            if !following && !due_check {
                continue;
            }
            let Some(wallet) = wallet_of(snapshot, tap.id()) else {
                continue;
            };
            match chain.read_tap(tap.network(), wallet, tap.id()).await {
                Ok(t) => {
                    if let Ok(mut c) = self.taps_live.checked.lock() {
                        c.insert(tap.id().clone(), now);
                    }
                    let landed_settle = tap.settle().as_ref().is_some_and(|_| match t {
                        Some(ct) => ct.settled_at() > tap.settled_at(),
                        None => true,
                    });
                    if !landed_settle
                        && tap
                            .settle()
                            .as_ref()
                            .is_some_and(|s| now.saturating_sub(s.at()) >= resend)
                    {
                        reads.stale_settles.push(tap.id().clone());
                    }
                    let landed_close = t.is_none_or(|ct| ct.closed_at().is_some());
                    if !landed_close
                        && tap
                            .close()
                            .as_ref()
                            .is_some_and(|s| now.saturating_sub(s.at()) >= resend)
                    {
                        reads.stale_closes.push(tap.id().clone());
                    }
                    reads.seen.push((tap.id().clone(), t));
                }
                Err(e) => {
                    tracing::warn!(target: Action::Market.target(), "reading tap {}: {e}", tap.id());
                }
            }
        }
        reads
    }

    /// Apply what was seen, and forget stale sends; `None` when the ledger
    /// could not be written.
    async fn apply_reads(&self, reads: &Reads, now: u64) -> Option<meter::Taps> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        for (id, t) in &reads.seen {
            let Some(tap) = next.taps.taps().get(id).cloned() else {
                continue;
            };
            if let Some(ct) = t {
                if let Some(s) = tap.settle() {
                    if ct.settled_at() > tap.settled_at() {
                        meter::settled(&mut next.taps, id, s.amount(), ct.settled_at());
                    }
                }
                if let Some(closed_at) = ct.closed_at() {
                    if tap.closed_at().is_none() {
                        meter::closed(&mut next.taps, id, closed_at);
                    }
                }
            } else {
                // Solana closes a tap's account once it is closed and
                // settled to its close: finished.
                if let Some(s) = tap.settle() {
                    meter::settled(
                        &mut next.taps,
                        id,
                        s.amount(),
                        tap.closed_at().unwrap_or(now),
                    );
                }
                let at = tap.closed_at().unwrap_or(now);
                meter::closed(&mut next.taps, id, at);
                if let Some(t) = next.taps.taps_mut().get_mut(id) {
                    t.set_done(true);
                }
            }
        }
        for id in &reads.stale_settles {
            if let Some(t) = next.taps.taps_mut().get_mut(id) {
                t.set_settle(None);
            }
        }
        for id in &reads.stale_closes {
            if let Some(t) = next.taps.taps_mut().get_mut(id) {
                t.set_close(None);
            }
        }
        meter::tidy(&mut next.taps, now);
        if next != state.state {
            if let Err(e) = self.commit(&mut state, next).await {
                tracing::error!(target: Action::Market.target(), "could not record tap progress: {e}");
                return None;
            }
        }
        Some(state.taps.clone())
    }
}
