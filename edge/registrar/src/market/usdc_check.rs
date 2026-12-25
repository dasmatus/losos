//! Checking a USDC payment on its chain before the ledger counts it: the
//! endpoint and escrow are the configured ones, and the transaction paid
//! what the order's invoice asked.

use super::{Escrow, EscrowStep, HeldAt, Market, MarketError, RefundReason};
use crate::action::Action;
use crate::stablecoin::{UsdcChain, UsdcOpts};

impl Market {
    /// Log a settlement that cannot work as configured.
    fn misconfigured(chain: &UsdcChain, error: &MarketError) {
        tracing::error!(
            target: Action::Market.target(),
            "USDC settlement on {} is misconfigured: {error}",
            chain.network().key(),
        );
    }

    /// The releaser key the escrow takes orders from.
    async fn releaser(
        chain: &UsdcChain,
        usdc: &UsdcOpts,
    ) -> Result<crate::evm_tx::Releaser, MarketError> {
        crate::evm_tx::Releaser::read(std::path::Path::new(
            usdc.releaser_file()
                .as_deref()
                .ok_or(MarketError::Unconfigured)?,
        ))
        .await
        .inspect_err(|e| Self::misconfigured(chain, e))
    }

    /// A `LososEscrow.pay` on an EVM chain, confirmed.
    pub(super) async fn evm_held(
        url: &str,
        chain: &UsdcChain,
        usdc: &UsdcOpts,
        tx: &str,
        expected: &crate::stablecoin::ExpectedPayment,
        order_id: &str,
    ) -> Result<HeldAt, MarketError> {
        let releaser = Self::releaser(chain, usdc).await?;
        crate::stablecoin::check_endpoint(url, chain, releaser.address())
            .await
            .inspect_err(|e| Self::misconfigured(chain, e))?;
        let receipt = crate::stablecoin::fetch_receipt(url, tx).await?;
        let deposit = crate::stablecoin::payment_matches(&receipt, expected)
            .map_err(MarketError::Conflict)?;
        let tip = crate::stablecoin::block_number(url).await?;
        crate::stablecoin::confirmed(&receipt, &tip).map_err(MarketError::Conflict)?;
        let seller = crate::stablecoin::check_seller(url, chain, expected.seller())
                .await?
                .inspect_err(|why| {
                    tracing::warn!(
                        target: Action::Market.target(),
                        "order {order_id} was paid on {} to a seller who cannot receive it ({why}); refunding",
                        chain.network().key(),
                    );
                })
                .is_ok();
        Ok(HeldAt {
            deposit,
            account: None,
            deadline: None,
            seller_ok: seller,
            keys: crate::escrow_boxes::DepositKeys::build()
                .buyer_box(format!(
                    "0x{}",
                    crate::identity::to_hex(&expected.buyer_box())
                ))
                .seller_box(format!(
                    "0x{}",
                    crate::identity::to_hex(&expected.seller_box())
                ))
                .gross(
                    u64::try_from(expected.gross())
                        .map_err(|_| MarketError::Conflict("the amount is too large"))?,
                )
                .done(),
        })
    }

    /// A deposit into `losos-escrow` on Solana.
    pub(super) async fn solana_escrow_held(
        url: &str,
        chain: &UsdcChain,
        usdc: &UsdcOpts,
        tx: &str,
        expected: &crate::solana_escrow::ExpectedDeposit,
    ) -> Result<HeldAt, MarketError> {
        let releaser = Self::releaser(chain, usdc).await?;
        let releaser = crate::solana_escrow::SolanaReleaser::from_releaser(&releaser);
        let genesis = chain
            .genesis()
            .as_deref()
            .or(chain.network().genesis())
            .ok_or(MarketError::Unconfigured)?;
        crate::solana::check_genesis(url, genesis)
            .await
            .inspect_err(|e| Self::misconfigured(chain, e))?;
        crate::solana_escrow::check_config(
            url,
            expected.program(),
            chain.treasury(),
            chain.network().usdc(),
            &releaser.address(),
        )
        .await
        .inspect_err(|e| Self::misconfigured(chain, e))?;
        // A test network may run a program still being worked on.
        if !chain.network().test() {
            crate::solana_escrow::check_final(url, expected.program())
                .await
                .inspect_err(|e| Self::misconfigured(chain, e))?;
        }
        let found = crate::solana::fetch_transaction(url, tx).await?;
        let account = crate::solana_escrow::deposit_of(&found, expected.program())
            .map_err(MarketError::Conflict)?;
        let deposit = crate::solana_escrow::read_deposit(url, expected.program(), &account)
            .await?
            .ok_or(MarketError::Conflict(
                "the escrow holds no such deposit; it may have been paid out already",
            ))?;
        crate::solana_escrow::deposit_matches(&deposit, expected).map_err(MarketError::Conflict)?;
        Ok(HeldAt {
            deposit: 0,
            account: Some(account),
            deadline: Some(expected.deadline()),
            seller_ok: true,
            keys: crate::escrow_boxes::DepositKeys::build()
                .buyer_box(crate::solana::base58_encode(&deposit.buyer_box()))
                .seller_box(crate::solana::base58_encode(&deposit.seller_box()))
                .gross(deposit.gross())
                .done(),
        })
    }

    /// A transfer straight to the seller on a direct-pay Solana edge.
    pub(super) async fn solana_checked(
        url: &str,
        chain: &UsdcChain,
        tx: &str,
        expected: &crate::solana::ExpectedTransfer,
    ) -> Result<(), MarketError> {
        let genesis = chain
            .genesis()
            .as_deref()
            .or(chain.network().genesis())
            .ok_or(MarketError::Unconfigured)?;
        crate::solana::check_genesis(url, genesis)
            .await
            .inspect_err(|e| Self::misconfigured(chain, e))?;
        let found = crate::solana::fetch_transaction(url, tx).await?;
        crate::solana::transfer_matches(&found, expected).map_err(MarketError::Conflict)?;
        Ok(())
    }
}

impl HeldAt {
    /// The escrow record of this deposit on `network`: held until its slot
    /// is over (`crate::slots`), or going back at once with a `reason`.
    pub(super) fn escrow(&self, network: &str, reason: Option<RefundReason>) -> Escrow {
        Escrow {
            network: network.to_string(),
            deposit: self.deposit,
            account: self.account.clone(),
            deadline: self.deadline,
            step: if reason.is_some() {
                EscrowStep::Refund
            } else {
                EscrowStep::Held
            },
            reason,
            tx: None,
            sent_at: None,
            refund: None,
            keys: Some(self.keys.clone()),
            approval: None,
        }
    }
}
