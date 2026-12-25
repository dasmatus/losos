//! Placing and paying a hardware order: the edge prices the cart, then
//! counts one USDC transfer from the named wallet to the treasury.

use std::path::Path;

use super::super::{now_secs, random_id, Market, MarketError, MarketState};
use super::{HardwareInvoice, HardwareOrder, HardwarePayment, HardwareReceipt, NewHardwareOrder};
use crate::action::Action;
use crate::stablecoin::{address_bytes, ChainPublic, Family, UsdcChain};

impl Market {
    /// Price a cart from the catalogue and keep the order until it is paid.
    pub(crate) async fn order_hardware(
        &self,
        buyer: &str,
        req: NewHardwareOrder,
    ) -> Result<HardwareInvoice, MarketError> {
        let catalogue = self.hardware()?;
        let amount =
            crate::hardware::total(&catalogue.price(&req.items).map_err(MarketError::Invalid)?);
        req.ship.check(catalogue.countries())?;
        let from = req.from.trim().to_ascii_lowercase();
        address_bytes(&from).ok_or(MarketError::Invalid("from is not an EVM address"))?;
        let chains: Vec<ChainPublic> = self
            .opts
            .usdc
            .chains()
            .iter()
            .filter(|chain| chain.network().family() == Family::Evm)
            .map(UsdcChain::public)
            .collect();
        if chains.is_empty() {
            return Err(MarketError::Unconfigured);
        }
        let order_id = random_id("hw")?;
        let now = now_secs();
        let order = HardwareOrder {
            buyer: buyer.to_string(),
            lines: req.items,
            amount,
            currency: catalogue.currency().clone(),
            ship: req.ship,
            from,
            created_at: now,
            paid: None,
        };
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        next.drop_stale_hardware(now);
        next.hardware_orders.insert(order_id.clone(), order);
        self.commit(&mut state, next).await?;
        Ok(HardwareInvoice {
            order_id,
            amount,
            currency: catalogue.into_currency(),
            chains,
        })
    }

    /// Count `tx` as the payment of the buyer's hardware order.
    pub(crate) async fn pay_hardware(
        &self,
        buyer: &str,
        order_id: &str,
        tx: &str,
        network: Option<&str>,
    ) -> Result<HardwareReceipt, MarketError> {
        let chain = Self::usdc_chain(&self.opts.usdc, network)?;
        let tx = crate::stablecoin::normalize_tx(tx)
            .ok_or(MarketError::Invalid("tx is not a transaction hash"))?;
        let (from, amount) = {
            let state = self.state.lock().await;
            let order = Self::own_hardware_order(&state, buyer, order_id)?;
            if order.paid.is_some() {
                return Ok(HardwareReceipt {
                    order_id: order_id.to_string(),
                    paid: true,
                });
            }
            Self::fee_tx_unused(&state, &tx)?;
            (
                address_bytes(&order.from).ok_or(MarketError::NotFound)?,
                order.amount,
            )
        };
        if self.treasury_transfer(&chain, &tx, from).await? < amount {
            return Err(MarketError::Conflict("the transfer is less than the order"));
        }
        let mut state = self.state.lock().await;
        Self::fee_tx_unused(&state, &tx)?;
        let mut next = state.clone();
        if let Some(order) = next.hardware_orders.get_mut(order_id) {
            order.paid = Some(HardwarePayment {
                tx: tx.clone(),
                network: chain.network().key().to_string(),
                paid_at: now_secs(),
            });
        }
        self.commit(&mut state, next).await?;
        tracing::info!(target: Action::Market.target(), "hardware order {order_id} was paid in {tx}");
        Ok(HardwareReceipt {
            order_id: order_id.to_string(),
            paid: true,
        })
    }

    fn own_hardware_order<'a>(
        state: &'a MarketState,
        buyer: &str,
        order_id: &str,
    ) -> Result<&'a HardwareOrder, MarketError> {
        state
            .hardware_orders
            .get(order_id)
            .filter(|order| order.buyer == buyer)
            .ok_or(MarketError::NotFound)
    }

    /// What a confirmed USDC transfer from `from` paid the treasury on an
    /// EVM `chain`, in cents: USDC has six decimals, a fraction of a cent is
    /// not counted.
    pub(in crate::market) async fn treasury_transfer(
        &self,
        chain: &UsdcChain,
        tx: &str,
        from: [u8; 20],
    ) -> Result<u64, MarketError> {
        if chain.network().family() != Family::Evm {
            return Err(MarketError::Invalid(
                "this is paid in USDC on an EVM network",
            ));
        }
        let token = address_bytes(chain.network().usdc()).ok_or(MarketError::Unconfigured)?;
        let treasury = address_bytes(chain.treasury()).ok_or(MarketError::Unconfigured)?;
        let url = crate::stablecoin::read_rpc_url(Path::new(chain.rpc_file())).await?;
        crate::stablecoin::check_chain_id(&url, chain)
            .await
            .inspect_err(|e| {
                tracing::error!(
                    target: Action::Market.target(),
                    "USDC settlement on {} is misconfigured: {e}",
                    chain.network().key(),
                );
            })?;
        let receipt = crate::stablecoin::fetch_receipt(&url, tx).await?;
        let paid = crate::stablecoin::fee_transfer(&receipt, token, treasury, from)
            .map_err(MarketError::Conflict)?;
        let head = crate::stablecoin::block_number(&url).await?;
        crate::stablecoin::confirmed(&receipt, &head).map_err(MarketError::Conflict)?;
        Ok(u64::try_from(paid / 10_000).unwrap_or(u64::MAX))
    }
}
