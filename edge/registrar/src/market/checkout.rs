//! A buyer's checkout: the order a listing makes, and the invoice it is
//! paid by.

use super::{
    available, expire_stale, fee_bps_for, fee_offset_for, namespace_for, now_secs, pending_live,
    quote, random_id, CheckoutView, Kind, Market, MarketError, MarketState, NewOrder, Order,
    OrderStatus, Sharing, COINS_PAUSED, MAX_PENDING_PER_BUYER, NO_ESCROW_KEYS, USDC_HOLD_SECS,
};

impl Market {
    pub(crate) async fn create_order(
        &self,
        buyer: &str,
        new: NewOrder,
        sharing: &Sharing,
    ) -> Result<CheckoutView, MarketError> {
        let now = now_secs();
        let (order, coins) = {
            let mut state = self.state.lock().await;
            let (order, coins_paused) = self.checkout_order(&state, buyer, &new, sharing, now)?;
            let mut next = state.clone();
            expire_stale(&mut next, now);
            next.orders.insert(order.id.clone(), order.clone());
            self.commit(&mut state, next).await?;
            let coins = if coins_paused {
                Vec::new()
            } else {
                self.coins_of(&state, &order.seller)
            };
            (order, coins)
        };

        let opts = self.opts.usdc.clone();
        let mut invoice = crate::stablecoin::invoice(
            &opts,
            &order.id,
            crate::stablecoin::PayTo {
                evm: order.pay_to.as_deref(),
                solana: order.pay_to_solana.as_deref(),
            },
            order.boxes.as_ref(),
            order.amount,
            order.fee + order.fee_offset,
            order.created_at.saturating_add(USDC_HOLD_SECS),
        );
        invoice.fee_offset = (order.fee_offset > 0)
            .then(|| crate::stablecoin::cents_to_usdc(order.fee_offset).to_string());
        if invoice.chains.is_empty() && coins.is_empty() {
            if order.boxes.is_none() && (order.pay_to.is_some() || order.pay_to_solana.is_some()) {
                return Err(MarketError::Conflict(NO_ESCROW_KEYS));
            }
            return Err(MarketError::Conflict("the seller has no payout address"));
        }
        invoice.coins = coins.iter().map(|c| c.key()).collect();
        Ok(CheckoutView {
            mode: self.mode,
            order_id: order.id.clone(),
            amount: order.amount,
            fee: order.fee,
            currency: order.currency.clone(),
            stablecoin: invoice,
        })
    }

    /// The order `new` would make, checked against the ledger as it stands,
    /// and whether the seller's coins are paused.
    fn checkout_order(
        &self,
        state: &MarketState,
        buyer: &str,
        new: &NewOrder,
        sharing: &Sharing,
        now: u64,
    ) -> Result<(Order, bool), MarketError> {
        let listing = state
            .listings
            .get(&new.listing_id)
            .filter(|l| l.active)
            .cloned()
            .ok_or(MarketError::NotFound)?;
        let seller = state
            .sellers
            .get(&listing.seller)
            .filter(|_| self.accepts(state, &listing.seller))
            .cloned()
            .ok_or(MarketError::NotFound)?;
        // Not for sale while the seller has stopped sharing it.
        if !sharing.allows(&listing.seller, listing.kind) {
            return Err(MarketError::NotFound);
        }
        if matches!(listing.kind, Kind::Storage | Kind::Vm) && namespace_for(buyer).is_none() {
            return Err(MarketError::Invalid(
                "appliance id cannot name a storage namespace",
            ));
        }
        listing.kind.sellable()?;
        if listing.seller == buyer {
            return Err(MarketError::Invalid("cannot buy your own listing"));
        }
        let vm = self.vm_order_of(state, buyer, listing.kind, new)?;
        let q = quote(
            listing.unit_price,
            new.quantity,
            fee_bps_for(listing.kind, self.opts.fee_bps),
        )?;
        let unpaid = state
            .orders
            .values()
            .filter(|o| o.buyer == buyer && pending_live(o, now))
            .count();
        if unpaid >= MAX_PENDING_PER_BUYER {
            return Err(MarketError::Conflict(
                "too many unpaid checkouts; pay for one or let it expire first",
            ));
        }
        if new.quantity > available(state, &listing, now) {
            return Err(MarketError::Conflict("not enough units available"));
        }
        let usdc_payable = self.accepts_payouts(&seller);
        // A seller behind on coin fees is paid in USDC only, which
        // collects them; one who takes nothing else cannot be paid.
        let coins_paused = state
            .coin_sellers
            .get(&listing.seller)
            .is_some_and(|s| s.coins_paused(self.opts.coin_fee_limit, now));
        if !usdc_payable && coins_paused {
            return Err(MarketError::Conflict(COINS_PAUSED));
        }
        let fee_offset = if usdc_payable {
            fee_offset_for(state, &listing.seller, q.amount, q.fee, now)
        } else {
            0
        };
        let boxes = match (
            state.escrow_keys.get(buyer),
            state.escrow_keys.get(&listing.seller),
        ) {
            (Some(b), Some(s)) => Some(crate::escrow_boxes::OrderBoxes {
                buyer: b.clone(),
                seller: s.clone(),
            }),
            _ => None,
        };
        let order = Order {
            id: random_id("ord")?,
            listing_id: listing.id.clone(),
            buyer: buyer.to_string(),
            seller: listing.seller.clone(),
            kind: listing.kind,
            quantity: new.quantity,
            unit_price: listing.unit_price,
            amount: q.amount,
            fee: q.fee,
            currency: self.opts.currency.clone(),
            status: OrderStatus::Pending,
            created_at: now,
            paid_at: None,
            expires_at: None,
            volume: None,
            claim: None,
            vm,
            tx_hash: None,
            pay_to: seller.payout.clone(),
            pay_to_solana: if self.solana_takes_orders() {
                seller.payout_solana.clone()
            } else {
                None
            },
            paid_network: None,
            coin: None,
            escrow: None,
            fee_offset,
            offset_collected: false,
            offline_base: 0,
            boxes,
        };
        Ok((order, coins_paused))
    }
}
