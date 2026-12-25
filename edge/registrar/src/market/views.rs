//! A coin and an order as a box sees them.

use super::{paid_live, CoinPayment, CoinView, Order, OrderStatus, OrderView, VmView};
use crate::storage::Bought;

impl CoinView {
    pub(crate) fn of(order_id: &str, payment: &CoinPayment) -> Self {
        use crate::coins::{format_amount, Settlement};
        use losos_states::State;
        let coin = payment.quote.coin();
        let fmt = |a: u128| format_amount(coin, a);
        let waiting = Settlement::Waiting;
        let settlement = payment.settlement.as_ref().unwrap_or(&waiting);
        let (state, paid, due, extra, confirmations) = match *settlement {
            Settlement::Waiting => (State::Waiting, 0, None, None, None),
            Settlement::Seen { paid } => (State::Seen, paid, None, None, Some(0)),
            Settlement::Underpaid { paid, due } => (State::Underpaid, paid, Some(due), None, None),
            Settlement::Confirming {
                paid,
                confirmations,
                ..
            } => (State::Confirming, paid, None, None, Some(confirmations)),
            Settlement::Paid { paid, extra } => {
                (State::Paid, paid, None, (extra > 0).then_some(extra), None)
            }
            Settlement::Late { paid, due_now } => (State::Late, paid, Some(due_now), None, None),
            Settlement::Repricing { paid } => (State::Repricing, paid, None, None, None),
        };
        Self {
            coin: coin.key(),
            address: payment.address.clone(),
            amount: fmt(payment.quote.amount()),
            uri: crate::coins::payment_uri(
                coin,
                &payment.address,
                payment.quote.amount(),
                order_id,
            ),
            pay_before: payment.quote.pay_before(),
            state,
            paid: fmt(paid),
            due: due.map(fmt),
            extra: extra.map(fmt),
            confirmations,
            required: crate::coins::confirmations_for(coin, payment.quote.usd_cents()),
            txs: payment.txs.clone(),
        }
    }
}

impl OrderView {
    pub(super) fn of(
        order: &Order,
        now: u64,
        vm_domain: Option<&str>,
        volume_ok: Option<bool>,
    ) -> Self {
        Self {
            id: order.id.clone(),
            listing_id: order.listing_id.clone(),
            kind: order.kind,
            unit: order.kind.unit(),
            quantity: order.quantity,
            amount: order.amount,
            fee: order.fee,
            fee_offset: order.fee_offset,
            seller_net: order
                .amount
                .saturating_sub(order.fee)
                .saturating_sub(order.fee_offset),
            currency: order.currency.clone(),
            status: order.status,
            created_at: order.created_at,
            paid_at: order.paid_at,
            expires_at: order.expires_at,
            expired: order.status == OrderStatus::Paid && !paid_live(order, now),
            volume: order.is_stored().then(|| Bought::volume(&order.id)),
            volume_ok,
            vm: order.vm.as_ref().map(|vm| VmView {
                image: vm.image().clone(),
                name: vm.name().clone(),
                address: vm_domain
                    .filter(|_| vm.running())
                    .map(|d| format!("https://{}.{d}", crate::vms::stem(&order.id))),
                created: vm.made(),
                halted: vm.halted(),
            }),
            tx: order.tx_hash.clone(),
            network: order.paid_network.clone(),
            coin: order.coin.as_ref().map(|c| CoinView::of(&order.id, c)),
            escrow: order.escrow.clone(),
            payout_at: crate::slots::payout_at(order),
        }
    }
}
