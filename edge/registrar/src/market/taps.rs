//! Pay as you go in the market: AI models billed per token through taps
//! ([`crate::meter`]) on the groups [`crate::inference`] runs.
//!
//! A buyer box asks for a quote, its wallet tops up its balance and opens
//! the quote's taps in the escrow, and the box confirms. From then on every
//! request is checked against what the wallet holds and what the taps allow
//! per hour, served by the group's head here, and billed for the tokens the
//! head counted. The settle pass sends what was used to each box's tap in
//! one escrow call per tap, hourly on Solana and daily (or at a dollar) on
//! EVM chains, and closes the taps of a meter that ended.

use super::super::meter::Meter;
use crate::meter::Tap;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde::Serialize;
use serde_json::{json, Value};

use super::{now_secs, random_id, Market, MarketError, MarketState};
use crate::action::Action;
use crate::inference::{chat_ask, chat_body, GroupState, Inference};
use crate::meter::{self, ChainTap, EndReason, MeterState, Payee, Refusal, WalletView, E6};
use crate::stablecoin::{Family, UsdcChain, UsdcOpts};

mod holds;
mod overview;
mod pass;
mod sends;

pub type ChainFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, MarketError>> + Send + 'a>>;

/// What the market needs of the escrow for taps. [`EscrowChain`] talks to
/// the configured chains; tests use an escrow kept in memory.
pub trait TapChain: Send + Sync {
    /// The 32 bytes the wallet passes for tap `tap` on `network`. The
    /// escrow keeps the tap under these and the wallet that opened it, so
    /// every call that reads or moves a tap names the wallet too.
    fn tap_key(&self, network: &str, tap: &str) -> Option<[u8; 32]>;
    /// A payout address as the escrow's 32-byte key.
    fn payee_key(&self, network: &str, address: &str) -> Option<[u8; 32]>;
    /// A 32-byte key written the way `network` writes addresses.
    fn wallet_name(&self, network: &str, key: &[u8; 32]) -> String;
    /// `wallet`'s tap `tap`, if the escrow has it.
    fn read_tap<'a>(
        &'a self,
        network: &'a str,
        wallet: &'a str,
        tap: &'a str,
    ) -> ChainFuture<'a, Option<ChainTap>>;
    fn read_wallet<'a>(&'a self, network: &'a str, wallet: &'a str) -> ChainFuture<'a, WalletView>;
    /// Send a settle of `amount` on `wallet`'s tap and return its
    /// transaction.
    fn settle<'a>(
        &'a self,
        network: &'a str,
        wallet: &'a str,
        tap: &'a str,
        amount: u64,
        replace: bool,
    ) -> ChainFuture<'a, String>;
    fn close<'a>(
        &'a self,
        network: &'a str,
        wallet: &'a str,
        tap: &'a str,
        replace: bool,
    ) -> ChainFuture<'a, String>;
}

/// Solana: the program, its config, the treasury and the mint.
type SolanaParts = ([u8; 32], [u8; 32], [u8; 32], [u8; 32]);

/// The escrows of the configured USDC networks, signed by the releaser key.
pub struct EscrowChain {
    usdc: Option<UsdcOpts>,
}

impl EscrowChain {
    #[must_use]
    pub fn new(usdc: Option<UsdcOpts>) -> Self {
        Self { usdc }
    }

    fn chain(&self, network: &str) -> Result<&UsdcChain, MarketError> {
        self.usdc
            .as_ref()
            .and_then(|u| u.chain(network))
            .filter(|c| c.pay().is_some())
            .ok_or(MarketError::Unconfigured)
    }

    async fn releaser(&self) -> Result<crate::evm_tx::Releaser, MarketError> {
        match self
            .usdc
            .as_ref()
            .and_then(|u| u.releaser_file().as_deref())
        {
            Some(file) => crate::evm_tx::Releaser::read(std::path::Path::new(file)).await,
            None => Err(MarketError::Unconfigured),
        }
    }

    async fn url(chain: &UsdcChain) -> Result<String, MarketError> {
        crate::stablecoin::read_rpc_url(std::path::Path::new(chain.rpc_file())).await
    }

    /// Solana: the program, its config for this treasury and mint, and the
    /// two keys.
    fn solana_parts(chain: &UsdcChain) -> Result<SolanaParts, MarketError> {
        use crate::solana_escrow::{config_address, key};
        let program = chain
            .pay()
            .as_deref()
            .and_then(key)
            .ok_or(MarketError::Unconfigured)?;
        let treasury = key(chain.treasury()).ok_or(MarketError::Unconfigured)?;
        let mint = key(chain.network().usdc()).ok_or(MarketError::Unconfigured)?;
        Ok((
            program,
            config_address(&program, &treasury, &mint),
            treasury,
            mint,
        ))
    }

    async fn solana_step(
        &self,
        network: &str,
        wallet: &str,
        tap: &str,
        step: crate::solana_escrow::TapStep,
    ) -> Result<String, MarketError> {
        use crate::solana_escrow::{send_tap, tap_id_bytes, tap_state, SolanaReleaser, TapParties};
        let chain = self.chain(network)?;
        let url = Self::url(chain).await?;
        let (program, config, treasury, mint) = Self::solana_parts(chain)?;
        let id = tap_id_bytes(tap);
        let buyer = crate::solana_escrow::key(wallet)
            .ok_or(MarketError::Invalid("not a wallet address"))?;
        let pay = chain.pay().as_deref().unwrap_or_default();
        let seen = tap_state(&url, pay, &config, &buyer, id)
            .await?
            .ok_or(MarketError::Conflict("the escrow has no such tap"))?;
        let parties = TapParties::new(program, mint, treasury, id, &seen);
        let releaser = SolanaReleaser::from_releaser(&self.releaser().await?);
        send_tap(&url, &releaser, &parties, step).await
    }

    async fn evm_send(
        &self,
        network: &str,
        data: Vec<u8>,
        replace: bool,
    ) -> Result<String, MarketError> {
        let chain = self.chain(network)?;
        let chain_id = chain
            .network()
            .chain_id()
            .ok_or(MarketError::Unconfigured)?;
        let to = chain
            .pay()
            .as_deref()
            .and_then(crate::stablecoin::address_bytes)
            .ok_or(MarketError::Unconfigured)?;
        let url = Self::url(chain).await?;
        let releaser = self.releaser().await?;
        crate::evm_tx::send(&url, chain_id, &releaser, to, data, replace).await
    }

    fn family(&self, network: &str) -> Option<Family> {
        self.usdc
            .as_ref()
            .and_then(|u| u.chain(network))
            .map(|c| c.network().family())
    }
}

impl TapChain for EscrowChain {
    fn tap_key(&self, network: &str, tap: &str) -> Option<[u8; 32]> {
        match self.family(network)? {
            Family::Evm => Some(crate::stablecoin::order_id_hash(tap)),
            Family::Solana => Some(crate::solana_escrow::tap_id_bytes(tap)),
        }
    }

    fn payee_key(&self, network: &str, address: &str) -> Option<[u8; 32]> {
        match self.family(network)? {
            Family::Evm => {
                crate::stablecoin::address_bytes(address).map(crate::evm_tx::address_word)
            }
            Family::Solana => crate::solana_escrow::key(address),
        }
    }

    fn wallet_name(&self, network: &str, key: &[u8; 32]) -> String {
        match self.family(network) {
            Some(Family::Solana) => crate::solana::base58_encode(key),
            _ => format!("0x{}", crate::identity::to_hex(&key[12..])),
        }
    }

    fn read_tap<'a>(
        &'a self,
        network: &'a str,
        wallet: &'a str,
        tap: &'a str,
    ) -> ChainFuture<'a, Option<ChainTap>> {
        Box::pin(async move {
            let chain = self.chain(network)?;
            let url = Self::url(chain).await?;
            let pay = chain.pay().as_deref().unwrap_or_default();
            match chain.network().family() {
                Family::Evm => {
                    let w = crate::stablecoin::address_bytes(wallet)
                        .ok_or(MarketError::Invalid("not a wallet address"))?;
                    crate::stablecoin::tap_state(&url, pay, crate::stablecoin::tap_key(w, tap))
                        .await
                }
                Family::Solana => {
                    let (_, config, _, _) = Self::solana_parts(chain)?;
                    let w = crate::solana_escrow::key(wallet)
                        .ok_or(MarketError::Invalid("not a wallet address"))?;
                    crate::solana_escrow::tap_state(
                        &url,
                        pay,
                        &config,
                        &w,
                        crate::solana_escrow::tap_id_bytes(tap),
                    )
                    .await
                }
            }
        })
    }

    fn read_wallet<'a>(&'a self, network: &'a str, wallet: &'a str) -> ChainFuture<'a, WalletView> {
        Box::pin(async move {
            let chain = self.chain(network)?;
            let url = Self::url(chain).await?;
            let pay = chain.pay().as_deref().unwrap_or_default();
            match chain.network().family() {
                Family::Evm => {
                    let w = crate::stablecoin::address_bytes(wallet)
                        .ok_or(MarketError::Invalid("not a wallet address"))?;
                    crate::stablecoin::wallet_view(&url, pay, w).await
                }
                Family::Solana => {
                    let (_, config, _, _) = Self::solana_parts(chain)?;
                    let w = crate::solana_escrow::key(wallet)
                        .ok_or(MarketError::Invalid("not a wallet address"))?;
                    crate::solana_escrow::wallet_view(&url, pay, &config, w).await
                }
            }
        })
    }

    fn settle<'a>(
        &'a self,
        network: &'a str,
        wallet: &'a str,
        tap: &'a str,
        amount: u64,
        replace: bool,
    ) -> ChainFuture<'a, String> {
        Box::pin(async move {
            match self.family(network).ok_or(MarketError::Unconfigured)? {
                Family::Evm => {
                    let data = crate::evm_tx::settle_tap_data(evm_tap_key(wallet, tap)?, amount);
                    self.evm_send(network, data, replace).await
                }
                Family::Solana => {
                    self.solana_step(
                        network,
                        wallet,
                        tap,
                        crate::solana_escrow::TapStep::Settle(amount),
                    )
                    .await
                }
            }
        })
    }

    fn close<'a>(
        &'a self,
        network: &'a str,
        wallet: &'a str,
        tap: &'a str,
        replace: bool,
    ) -> ChainFuture<'a, String> {
        Box::pin(async move {
            match self.family(network).ok_or(MarketError::Unconfigured)? {
                Family::Evm => {
                    let data = crate::evm_tx::close_tap_data(evm_tap_key(wallet, tap)?);
                    self.evm_send(network, data, replace).await
                }
                Family::Solana => {
                    self.solana_step(network, wallet, tap, crate::solana_escrow::TapStep::Close)
                        .await
                }
            }
        })
    }
}

/// The wallet whose taps the meter of `tap` runs on, once confirmed.
fn wallet_of<'a>(state: &'a meter::Taps, tap: &str) -> Option<&'a str> {
    let meter = state.taps().get(tap)?.meter().as_str();
    state.meters().get(meter)?.wallet().as_deref()
}

/// The key `LososEscrow` keeps `wallet`'s tap `tap` under.
fn evm_tap_key(wallet: &str, tap: &str) -> Result<[u8; 32], MarketError> {
    crate::stablecoin::address_bytes(wallet)
        .map(|w| crate::stablecoin::tap_key(w, tap))
        .ok_or(MarketError::Invalid("not a wallet address"))
}

/// How long a wallet's balance read from the chain is trusted. It can only
/// fall by the edge's own settles, which the ledger already counts, or by a
/// withdrawal, which waits two days behind an ask the read shows.
const WALLET_SECS: u64 = 60;
/// How often an open tap is read back, to notice a wallet that closed it.
const TAP_CHECK_SECS: u64 = 5 * 60;
/// How long a Solana transaction may stay unseen before it is sent again:
/// its blockhash lasts about a minute.
const SOLANA_RESEND_SECS: u64 = 3 * 60;
/// Runway under which the buyer is warned.
pub const WARN_RUNWAY_SECS: u64 = 24 * 3600;

/// One tap as the wallet opens it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotedTap {
    id: String,
    /// The 32 bytes the wallet passes to `openTaps` / `open_tap`, `0x` hex.
    key: String,
    /// The box's payout address the tap pays.
    seller: String,
    /// Base units per hour, decimal.
    rate: String,
}

/// What a buyer's wallet needs to open a meter's taps.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TapQuote {
    meter: String,
    model: String,
    network: String,
    chain: crate::stablecoin::ChainPublic,
    fee_bps: u32,
    spend_per_hour: String,
    taps: Vec<QuotedTap>,
    /// The wallet must open the taps by then, unix seconds.
    open_before: u64,
}

/// A buyer's meter as its box shows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeterView {
    id: String,
    model: String,
    network: String,
    state: MeterState,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wallet: Option<String>,
    spend_per_hour: String,
    boxes: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    group: Option<GroupState>,
    requests: u64,
    tokens_in: u64,
    tokens_out: u64,
    /// Billed in all, base units with six more decimals, decimal text.
    billed_e6: String,
    /// Settled to the boxes so far, base units.
    paid: String,
    created_at: u64,
}

/// A wallet as its box shows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletReport {
    network: String,
    wallet: String,
    #[serde(flatten)]
    view: WalletView,
    /// What is left once usage not yet settled is counted, base units.
    available: String,
    /// How long the balance lasts if every open meter on it spends as much
    /// as it allows, seconds. `None` while nothing is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    runway_secs: Option<u64>,
    /// The runway is under a day.
    low: bool,
}

/// A lending box's side.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LendingView {
    /// Base units settled to it, before the fee came off.
    paid: String,
    /// Used and not yet settled, base units.
    owed: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    group: Option<GroupState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lent_mib: Option<u64>,
}

/// Releases the meter's place when a request ends, however it ends.
struct OneAtATime<'a> {
    busy: &'a std::sync::Mutex<BTreeSet<String>>,
    meter: String,
}

impl Drop for OneAtATime<'_> {
    fn drop(&mut self) {
        if let Ok(mut b) = self.busy.lock() {
            b.remove(&self.meter);
        }
    }
}

/// Taps state kept beside the ledger, never written to it.
#[derive(Default)]
pub(super) struct TapsLive {
    /// Wallet balances read from the chain, by (network, wallet), and when.
    wallets: std::sync::Mutex<BTreeMap<(String, String), (WalletView, u64)>>,
    /// Meters with a request running.
    busy: std::sync::Mutex<BTreeSet<String>>,
    /// When each open tap was last read back.
    checked: std::sync::Mutex<BTreeMap<String, u64>>,
    /// What running requests may still cost, by wallet.
    holds: holds::Holds,
}

fn payout_of(state: &MarketState, seller: &str, family: Family) -> Option<String> {
    let s = state.sellers.get(seller)?;
    match family {
        Family::Evm => s.payout.clone(),
        Family::Solana => s.payout_solana.clone(),
    }
}

fn family_key(family: Family) -> &'static str {
    match family {
        Family::Evm => "evm",
        Family::Solana => "solana",
    }
}

impl Market {
    fn tap_chain(&self) -> &Arc<dyn TapChain> {
        &self.tap_chain
    }

    /// Use `chain` for taps instead of the configured escrows.
    #[must_use]
    pub fn with_tap_chain(mut self, chain: Arc<dyn TapChain>) -> Self {
        self.tap_chain = chain;
        self
    }

    fn tap_network(&self, network: Option<&str>) -> Result<UsdcChain, MarketError> {
        let usdc = &self.opts.usdc;
        let chain = Self::usdc_chain(usdc, network)?;
        if chain.pay().is_none() {
            return Err(MarketError::Invalid(
                "this network has no escrow on this edge; pick another",
            ));
        }
        Ok(chain)
    }

    async fn wallet(
        &self,
        network: &str,
        wallet: &str,
        fresh: bool,
    ) -> Result<WalletView, MarketError> {
        let key = (network.to_string(), wallet.to_string());
        let now = now_secs();
        if !fresh {
            if let Ok(cache) = self.taps_live.wallets.lock() {
                if let Some((view, at)) = cache.get(&key) {
                    if now.saturating_sub(*at) < WALLET_SECS {
                        return Ok(*view);
                    }
                }
            }
        }
        let view = self.tap_chain().read_wallet(network, wallet).await?;
        if let Ok(mut cache) = self.taps_live.wallets.lock() {
            cache.insert(key, (view, now));
        }
        Ok(view)
    }

    async fn taps_account(
        &self,
        inference: &Inference,
        tenant: &str,
    ) -> (Vec<MeterView>, Vec<WalletReport>) {
        let state = self.state.lock().await.taps.clone();
        let now = now_secs();
        let mut views = Vec::new();
        let mut wallets: BTreeSet<(String, String)> = BTreeSet::new();
        for m in state.meters().values().filter(|m| *m.buyer() == tenant) {
            // Old ended meters drop off after a month.
            if matches!(m.state(), MeterState::Ended | MeterState::Lapsed)
                && now.saturating_sub(m.created_at()) > 30 * 24 * 3600
            {
                continue;
            }
            if let Some(w) = m.wallet() {
                wallets.insert((m.network().clone(), w.clone()));
            }
            let paid: u64 = m
                .taps()
                .iter()
                .filter_map(|t| state.taps().get(t))
                .map(Tap::paid)
                .sum();
            views.push(MeterView {
                id: m.id().clone(),
                model: m.model().clone(),
                network: m.network().clone(),
                state: m.state(),
                reason: m.reason().map(EndReason::message),
                wallet: m.wallet().clone(),
                spend_per_hour: m.spend_per_hour().to_string(),
                boxes: m.taps().len(),
                group: inference.group(m.group()).await.map(|g| g.state()),
                requests: m.requests(),
                tokens_in: m.tokens_in(),
                tokens_out: m.tokens_out(),
                billed_e6: m.billed_e6().to_string(),
                paid: paid.to_string(),
                created_at: m.created_at(),
            });
        }
        views.sort_by_key(|v| std::cmp::Reverse(v.created_at));
        let mut reports = Vec::new();
        for (network, wallet) in wallets {
            let Ok(view) = self.wallet(&network, &wallet, false).await else {
                continue;
            };
            let available = meter::funds(&state, &wallet, &network, &view) / E6;
            let rate: u64 = state
                .meters()
                .values()
                .filter(|m| {
                    m.state() == MeterState::Open
                        && *m.network() == network
                        && m.wallet().as_deref() == Some(wallet.as_str())
                })
                .map(Meter::spend_per_hour)
                .sum();
            let runway_secs = (rate > 0).then(|| {
                u64::try_from(u128::from(available) * 3600 / u128::from(rate)).unwrap_or(u64::MAX)
            });
            reports.push(WalletReport {
                network,
                wallet,
                view,
                available: available.to_string(),
                runway_secs,
                low: runway_secs.is_some_and(|r| r < WARN_RUNWAY_SECS),
            });
        }
        (views, reports)
    }

    async fn lending(
        &self,
        inference: &Inference,
        lenders: &[(String, u16, u64)],
        tenant: &str,
    ) -> LendingView {
        let (paid, owed) = {
            let state = self.state.lock().await;
            meter::earned(&state.taps, tenant)
        };
        let group = inference.group_of(tenant).await;
        LendingView {
            paid: paid.to_string(),
            owed: owed.to_string(),
            model: group.as_ref().map(|g| g.model().clone()),
            group: group.map(|g| g.state()),
            lent_mib: lenders.iter().find(|l| l.0 == tenant).map(|l| l.2),
        }
    }

    /// Quote `model` for `buyer`, paying on `network` at most
    /// `spend_per_hour` base units per hour: pick or reuse its group and
    /// write down one tap per box, waiting for the wallet.
    ///
    /// # Errors
    /// Not enough boxes lend memory, the buyer already runs the model, or
    /// the limit is out of range.
    pub async fn tap_quote(
        &self,
        inference: &Inference,
        lenders: &[(String, u16, u64)],
        buyer: &str,
        model: &str,
        network: Option<&str>,
        spend_per_hour: u64,
    ) -> Result<TapQuote, MarketError> {
        let chain = self.tap_network(network)?;
        let family = chain.network().family();
        let sellers = self.state.lock().await.sellers.clone();
        let eligible = |id: &str| {
            sellers.get(id).is_some_and(|s| match family {
                Family::Evm => s.payout.is_some(),
                Family::Solana => s.payout_solana.is_some(),
            })
        };
        if inference.model(model).is_none() {
            return Err(MarketError::Invalid("this edge does not run that model"));
        }
        let group = inference
            .group_for(model, family_key(family), lenders, eligible)
            .await?;
        let mut state = self.state.lock().await;
        if meter::open_meter(&state.taps, buyer, model).is_some() {
            return Err(MarketError::Conflict(
                "this model already runs for you; stop it first",
            ));
        }
        let payees: Vec<Payee> = group
            .members()
            .iter()
            .map(|m| {
                payout_of(&state, m.tenant(), family).map(|address| {
                    Payee::build()
                        .seller(m.tenant().clone())
                        .mib(m.mib())
                        .address(address)
                        .done()
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(MarketError::Unavailable(
                "a box in this model's group can no longer be paid; try again later",
            ))?;
        let mut next = state.clone();
        let now = now_secs();
        let spec = meter::QuoteSpec::build()
            .buyer(buyer)
            .model(model)
            .group(group.id())
            .network(chain.network().key())
            .spend_per_hour(spend_per_hour)
            .fee_bps(self.opts.fee_bps)
            .payees(&payees)
            .now(now)
            .done();
        let id = meter::quote(&mut next.taps, &spec, |prefix| random_id(prefix).ok())
            .map_err(MarketError::Invalid)?;
        let m = next.taps.meters()[&id].clone();
        let mut taps = Vec::new();
        for t in m.taps() {
            let tap = &next.taps.taps()[t];
            let key = self
                .tap_chain()
                .tap_key(chain.network().key(), t)
                .ok_or(MarketError::Unconfigured)?;
            taps.push(QuotedTap {
                id: t.clone(),
                key: format!("0x{}", crate::identity::to_hex(&key)),
                seller: tap.payee().clone(),
                rate: tap.rate().to_string(),
            });
        }
        self.commit(&mut state, next).await?;
        Ok(TapQuote {
            meter: id,
            model: model.to_string(),
            network: chain.network().key().to_string(),
            chain: chain.public(),
            fee_bps: self.opts.fee_bps,
            spend_per_hour: spend_per_hour.to_string(),
            taps,
            open_before: now + meter::QUOTE_SECS,
        })
    }

    fn own_meter(
        state: &MarketState,
        buyer: &str,
        meter_id: &str,
    ) -> Result<meter::Meter, MarketError> {
        state
            .taps
            .meters()
            .get(meter_id)
            .filter(|m| *m.buyer() == buyer)
            .cloned()
            .ok_or(MarketError::NotFound)
    }

    /// The buyer's wallet says it opened the meter's taps: read them back
    /// under that wallet and open the meter if every one is as quoted. The
    /// escrow keeps a tap under its id and the wallet that opened it, so a
    /// wallet that copied the ids first holds taps of its own and changes
    /// nothing here.
    ///
    /// # Errors
    /// A tap is missing or differs from the quote, or `wallet` is not an
    /// address on the meter's network.
    pub async fn tap_confirm(
        &self,
        buyer: &str,
        meter_id: &str,
        wallet: &str,
    ) -> Result<MeterState, MarketError> {
        let m = Self::own_meter(&*self.state.lock().await, buyer, meter_id)?;
        if m.state() != MeterState::Quoted {
            return Ok(m.state());
        }
        let wallet_key = self
            .tap_chain()
            .payee_key(m.network(), wallet)
            .ok_or(MarketError::Invalid("not a wallet address on this network"))?;
        let wallet = self.tap_chain().wallet_name(m.network(), &wallet_key);
        let mut seen = BTreeMap::new();
        for t in m.taps() {
            if let Some(chain_tap) = self.tap_chain().read_tap(m.network(), &wallet, t).await? {
                seen.insert(t.clone(), chain_tap);
            }
        }
        let chain = Arc::clone(self.tap_chain());
        let network = m.network().clone();
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        meter::confirm(
            &mut next.taps,
            meter_id,
            &seen,
            |address| chain.payee_key(&network, address),
            |key| chain.wallet_name(&network, key),
            now_secs(),
        )
        .map_err(MarketError::Conflict)?;
        let opened = next.taps.meters()[meter_id].state();
        self.commit(&mut state, next).await?;
        if let Some(w) = state.taps.meters()[meter_id].wallet().clone() {
            if let Ok(mut cache) = self.taps_live.wallets.lock() {
                cache.remove(&(network, w));
            }
        }
        tracing::info!(target: Action::Market.target(), "meter {meter_id} is open");
        Ok(opened)
    }

    /// The buyer stops a meter: no more requests, and its taps are closed and
    /// settled one last time by the next pass.
    ///
    /// A quote stopped with the `wallet` that began opening it (the wallet
    /// failed partway) is read back from the escrow first: the taps it opened
    /// are closed like those of an open meter, and the wallet stays on the
    /// meter so its balance stays in view.
    ///
    /// # Errors
    /// Not the buyer's meter, or a `wallet` that is not an address there.
    pub async fn tap_stop(
        &self,
        buyer: &str,
        meter_id: &str,
        wallet: Option<&str>,
    ) -> Result<MeterState, MarketError> {
        let m = Self::own_meter(&*self.state.lock().await, buyer, meter_id)?;
        let mut opened = None;
        if let (MeterState::Quoted, Some(wallet)) = (m.state(), wallet) {
            let key = self
                .tap_chain()
                .payee_key(m.network(), wallet)
                .ok_or(MarketError::Invalid("not a wallet address on this network"))?;
            let wallet = self.tap_chain().wallet_name(m.network(), &key);
            let mut seen = BTreeMap::new();
            for t in m.taps() {
                if let Some(chain_tap) = self.tap_chain().read_tap(m.network(), &wallet, t).await? {
                    seen.insert(t.clone(), chain_tap);
                }
            }
            opened = Some((wallet, seen));
        }
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let changed = match &opened {
            Some((wallet, seen)) => meter::end_quoted(&mut next.taps, meter_id, seen, wallet),
            None => false,
        } || meter::end(&mut next.taps, meter_id, EndReason::Buyer);
        if !changed {
            return Ok(next.taps.meters()[meter_id].state());
        }
        let after = next.taps.meters()[meter_id].state();
        self.commit(&mut state, next).await?;
        Ok(after)
    }

    /// Refused unless the model's boxes are all up and loaded.
    fn group_ready(state: GroupState) -> Result<(), MarketError> {
        match state {
            GroupState::Ready => Ok(()),
            GroupState::Loading => Err(MarketError::Unavailable(
                "the model is still loading onto its boxes; try again in a few minutes",
            )),
            GroupState::Down => Err(MarketError::Unavailable(
                "a box of this model is restarting; try again in a few minutes",
            )),
        }
    }

    /// Serve one request on the buyer's meter and bill what the head counted.
    ///
    /// The prompt is counted first by the model's own tokenizer, so the most
    /// the request can cost (that prompt and every answer token asked for) is
    /// known before anything runs; a request the wallet or the hourly limit
    /// cannot cover is refused. One request at a time per meter. A request
    /// that fails is not billed.
    ///
    /// # Errors
    /// [`MarketError::PaymentRequired`], [`MarketError::Busy`],
    /// [`MarketError::Unavailable`], or a malformed request.
    pub async fn tap_chat(
        &self,
        inference: &Inference,
        buyer: &str,
        meter_id: &str,
        req: &Value,
    ) -> Result<Value, MarketError> {
        let m = Self::own_meter(&*self.state.lock().await, buyer, meter_id)?;
        if m.state() != MeterState::Open {
            return Err(MarketError::Conflict(Refusal::Closed.message()));
        }
        let model = inference
            .model(m.model())
            .ok_or(MarketError::Unavailable(
                "this edge no longer runs that model",
            ))?
            .clone();
        let group = inference
            .group(m.group())
            .await
            .ok_or(MarketError::Conflict(EndReason::GroupLeft.message()))?;
        Self::group_ready(group.state())?;
        let ask = chat_ask(req, model.context())?;
        let _turn = {
            let mut busy = self
                .taps_live
                .busy
                .lock()
                .map_err(|_| MarketError::Store("lock".into()))?;
            if !busy.insert(meter_id.to_string()) {
                return Err(MarketError::Busy(
                    "this model is still answering your last request",
                ));
            }
            OneAtATime {
                busy: &self.taps_live.busy,
                meter: meter_id.to_string(),
            }
        };
        let wallet = m
            .wallet()
            .clone()
            .ok_or(MarketError::Conflict(Refusal::Closed.message()))?;
        let view = self.wallet(m.network(), &wallet, false).await?;
        let prompt = inference.prompt_tokens(group.id(), ask.messages()).await?;
        if prompt.saturating_add(ask.max_tokens()) > u64::from(model.context()) {
            return Err(MarketError::Invalid(
                "the messages and the answer do not fit the model's context; send less or ask for fewer tokens",
            ));
        }
        let reserve = meter::cost_e6(
            prompt,
            ask.max_tokens(),
            model.price_in(),
            model.price_out(),
        );
        // Checked and held under the ledger's lock, so requests on the
        // wallet's other meters see this one's reserve as spent.
        let (room, hold) = {
            let state = self.state.lock().await;
            let others = self.taps_live.holds.held(m.network(), &wallet);
            let room = meter::headroom_beside(&state.taps, meter_id, &view, others, now_secs());
            let hold = matches!(room, Ok(r) if r >= reserve).then(|| {
                self.taps_live
                    .holds
                    .take(meter_id, m.network(), &wallet, reserve)
            });
            (room, hold)
        };
        match room {
            Err(Refusal::Closed) => return Err(MarketError::Conflict(Refusal::Closed.message())),
            Err(Refusal::Balance) => {
                return Err(MarketError::PaymentRequired(Refusal::Balance.message()))
            }
            Err(Refusal::Rate) => return Err(MarketError::PaymentRequired(Refusal::Rate.message())),
            Ok(room) if room < reserve => {
                return Err(MarketError::PaymentRequired(
                    "this request could cost more than your balance or hourly limit allows; ask for fewer tokens, top up, or allow more per hour",
                ))
            }
            Ok(_) => {}
        }
        let answer = inference.chat(group.id(), &chat_body(&ask)).await?;
        // What the head counted, never more than was reserved for.
        let tokens_in = answer.tokens_in().min(prompt);
        let tokens_out = answer.tokens_out().min(ask.max_tokens());
        let cost =
            meter::cost_e6(tokens_in, tokens_out, model.price_in(), model.price_out()).min(reserve);
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        meter::bill(&mut next.taps, meter_id, cost, tokens_in, tokens_out);
        let billed = next.taps.meters()[meter_id].billed_e6();
        self.commit(&mut state, next).await?;
        drop(hold);
        Ok(json!({
            "content": answer.content(),
            "finishReason": answer.finish_reason(),
            "tokensIn": tokens_in,
            "tokensOut": tokens_out,
            "costE6": cost.to_string(),
            "billedE6": billed.to_string(),
        }))
    }

    /// Groups whose meters are still waiting or open.
    pub async fn groups_in_use(&self) -> BTreeSet<String> {
        let state = self.state.lock().await;
        state
            .taps
            .meters()
            .values()
            .filter(|m| matches!(m.state(), MeterState::Quoted | MeterState::Open))
            .map(|m| m.group().clone())
            .collect()
    }

    /// End every meter on `group`, which stopped for good.
    pub async fn end_group(&self, group: &str, reason: EndReason) {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let ids: Vec<String> = next
            .taps
            .meters()
            .values()
            .filter(|m| *m.group() == group)
            .map(|m| m.id().clone())
            .collect();
        let mut changed = false;
        for id in ids {
            changed |= meter::end(&mut next.taps, &id, reason);
        }
        if changed {
            if let Err(e) = self.commit(&mut state, next).await {
                tracing::error!(target: Action::Market.target(), "could not end the meters of group {group}: {e}");
            }
        }
    }

    /// The taps of meters with a request running now.
    fn answering_taps(&self, taps: &meter::Taps) -> BTreeSet<String> {
        let busy = self.taps_live.busy.lock().map_or_default(|b| b.clone());
        busy.iter()
            .filter_map(|m| taps.meters().get(m))
            .flat_map(|m| m.taps().iter().cloned())
            .collect()
    }
}

#[cfg(test)]
mod tests;
