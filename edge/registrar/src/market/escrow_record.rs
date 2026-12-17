//! Recording the escrow calls a settling pass got mined: each deposit's new
//! step, the order a reclaimed payment lapses, and the fee collected.

use super::{
    collect_offset, collect_offset_share, now_secs, Escrow, EscrowJob, EscrowStep, Market,
    RefundReason,
};
use crate::action::Action;

impl Market {
    /// Write each `(job, before, after)` whose deposit still reads `before`.
    pub(super) async fn record_escrow_moves(&self, moved: Vec<(EscrowJob, Escrow, Escrow)>) {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let now = now_secs();
        for (job, before, mut after) in moved {
            match job {
                EscrowJob::Order(id) => {
                    let Some(order) = next.orders.get_mut(&id) else {
                        continue;
                    };
                    if order.escrow.as_ref() != Some(&before) {
                        continue;
                    }
                    let reclaimed = matches!(before.step, EscrowStep::Release | EscrowStep::Split)
                        && after.step == EscrowStep::Refunded;
                    if reclaimed {
                        tracing::warn!(
                            target: Action::Market.target(),
                            "order {id}: the buyer took the payment back before the edge released it; the order lapses",
                        );
                        after.reason = Some(RefundReason::BuyerReclaimed);
                        order.expires_at = Some(order.expires_at.map_or(now, |at| at.min(now)));
                    }
                    let paid_out =
                        before.step == EscrowStep::Release && after.step == EscrowStep::Released;
                    let settled =
                        before.step == EscrowStep::Split && after.step == EscrowStep::Settled;
                    let refund = after.refund.unwrap_or(0);
                    order.escrow = Some(after);
                    // The treasury has the fee, offset included, only now.
                    if paid_out {
                        collect_offset(&mut next, &id);
                    } else if settled {
                        collect_offset_share(&mut next, &id, refund);
                    }
                }
                EscrowJob::Stray(tx) => {
                    let Some(stray) = next.strays.get_mut(&tx) else {
                        continue;
                    };
                    if stray.escrow != before {
                        continue;
                    }
                    stray.escrow = after;
                }
            }
        }
        if let Err(e) = self.commit(&mut state, next).await {
            tracing::error!(
                target: Action::Market.target(),
                "could not record escrow progress: {e}",
            );
        }
    }
}
