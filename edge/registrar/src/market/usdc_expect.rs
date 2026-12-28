//! The payment a USDC order must show on its chain: what `Market::usdc_expected`
//! hands the checks once the order may be paid at all.

use super::{usdc_deadline, Expected, MarketError, Order, Seller, NO_ESCROW_KEYS};

impl Expected {
    /// A `LososEscrow.pay` on an EVM chain.
    pub(super) fn evm(
        order: &Order,
        order_id: &str,
        chain: &crate::stablecoin::UsdcChain,
        seller_now: Option<&Seller>,
    ) -> Result<Self, MarketError> {
        let no_payout = MarketError::Conflict("the seller has no payout address on that network");
        // An order made before the edge kept `pay_to` pays whatever
        // the seller had set; one made after pays what it invoiced.
        let seller = order
            .pay_to
            .as_deref()
            .or_else(|| seller_now.and_then(|s| s.payout.as_deref()))
            .and_then(crate::stablecoin::address_bytes)
            .ok_or(no_payout)?;
        let pay = chain
            .pay()
            .as_deref()
            .and_then(crate::stablecoin::address_bytes)
            .ok_or(MarketError::Unconfigured)?;
        let boxes = order
            .boxes
            .as_ref()
            .ok_or(MarketError::Conflict(NO_ESCROW_KEYS))?;
        let evm = |k: &crate::escrow_boxes::BoxKeys| {
            crate::stablecoin::address_bytes(k.evm()).ok_or(MarketError::Conflict(NO_ESCROW_KEYS))
        };
        Ok(Self::Evm(
            crate::stablecoin::ExpectedPayment::build()
                .pay(pay)
                .seller(seller)
                .order_id_hash(crate::stablecoin::order_id_hash(order_id))
                .gross(crate::stablecoin::cents_to_usdc(order.amount))
                .fee(crate::stablecoin::cents_to_usdc(
                    order.fee + order.fee_offset,
                ))
                .deadline(usdc_deadline(order))
                .buyer_box(evm(boxes.buyer())?)
                .seller_box(evm(boxes.seller())?)
                .done(),
        ))
    }

    /// A deposit into `losos-escrow`, or a transfer straight to the seller.
    pub(super) fn solana(
        order: &Order,
        order_id: &str,
        chain: &crate::stablecoin::UsdcChain,
    ) -> Result<Self, MarketError> {
        let no_payout = MarketError::Conflict("the seller has no payout address on that network");
        // Solana came with `pay_to_solana`, so every order that can
        // be paid there kept its address.
        let seller = order.pay_to_solana.clone().ok_or(no_payout)?;
        let gross = crate::stablecoin::cents_to_usdc(order.amount);
        let fee = crate::stablecoin::cents_to_usdc(order.fee + order.fee_offset);
        if chain.pay().is_some() {
            let boxes = order
                .boxes
                .as_ref()
                .ok_or(MarketError::Conflict(NO_ESCROW_KEYS))?;
            let (Some(buyer_box), Some(seller_box)) = (
                boxes.buyer().solana().as_deref(),
                boxes.seller().solana().as_deref(),
            ) else {
                return Err(MarketError::Conflict(NO_ESCROW_KEYS));
            };
            let expected = crate::solana_escrow::ExpectedDeposit::new(
                chain,
                &seller,
                crate::stablecoin::order_id_hash(order_id),
                gross,
                fee,
                usdc_deadline(order),
                (buyer_box, seller_box),
            )
            .ok_or(MarketError::Unconfigured)?;
            return Ok(Self::SolanaEscrow(expected));
        }
        Ok(Self::Solana(
            crate::solana::ExpectedTransfer::build()
                .mint(chain.network().usdc().to_string())
                .seller(seller)
                .treasury(chain.treasury().clone())
                .seller_amount(gross - fee)
                .fee(fee)
                .memo(crate::stablecoin::order_id_hash_hex(order_id))
                .done(),
        ))
    }
}
