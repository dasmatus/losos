//! Pay as you go: a prepaid USDC balance in the escrow, drawn down through
//! taps.
//!
//! A buyer keeps a balance in `LososEscrow` (EVM) or `losos-escrow` (Solana)
//! and opens a *tap* for every seller it draws on. A tap names one seller, a
//! most it may be billed per hour, and the platform's fee; the buyer's wallet
//! signs it, so it is the buyer's authorisation. The edge meters what was
//! really used and settles each tap from time to time with one call the
//! escrow checks against the rate: a stolen edge key can bill no more than
//! the buyer allowed, and only to the seller the buyer named.
//!
//! What a buyer meters here is an AI model run across a group of boxes
//! ([`crate::inference`]): one [`Meter`] per model and network, with one
//! [`Tap`] per box in the group, each billed its share of every request by
//! the memory it lends. A box that is offline serves nothing, so it bills
//! nothing; there is no refund rule because nothing is paid ahead.
//!
//! Amounts on the chain are USDC base units (a millionth of a dollar).
//! Usage accrues in millionths of a base unit, so a token priced at a
//! fraction of a base unit is still counted exactly, and is settled in whole
//! base units with the remainder carried over.
//!
//! Everything here is a pure function over [`Taps`]; `crate::market::Market`
//! keeps it in the market's ledger and moves the money.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// How long a buyer may wait between asking for a withdrawal and taking the
/// money. The escrow's `NOTICE`.
pub const NOTICE_SECS: u64 = 48 * 3600;
/// The most time one settle may bill for. The escrow's `MAX_ACCRUAL`.
pub const MAX_ACCRUAL_SECS: u64 = 7 * 24 * 3600;
/// How far into its accrual a tap opens: the escrow sets a new tap's
/// `settledAt` this long before the moment it opens, so a buyer can be served
/// up to an hour's worth at once rather than nothing until time passes. The
/// most a tap can ever bill is its rate times the time since it opened plus
/// this. The escrow's `HEADSTART`.
pub const HEADSTART_SECS: u64 = 3600;
/// How long a quote waits for the wallet to open its taps.
pub const QUOTE_SECS: u64 = 30 * 60;
/// Millionths of a base unit per base unit.
pub const E6: u64 = 1_000_000;
/// The most taps one meter opens: the escrow's `MAX_TAPS_PER_CALL`.
pub const MAX_TAPS: usize = 16;
/// An EVM tap is settled once it owes this much (a dollar), or a day after
/// its last settle, whichever comes first. Gas makes smaller ones wasteful.
pub const EVM_SETTLE_AT: u64 = 1_000_000;
pub const EVM_SETTLE_EVERY_SECS: u64 = 24 * 3600;
/// A Solana transaction costs a fraction of a cent: hourly.
pub const SOLANA_SETTLE_EVERY_SECS: u64 = 3600;
/// Clock drift between the edge and the chain the cap allows for. The edge
/// meters against a cap this much smaller than the escrow's, so a settle it
/// sends is never over the escrow's cap.
pub const CLOCK_MARGIN_SECS: u64 = 120;
/// How long a settle or close may sit unconfirmed before it is sent again.
pub const RESEND_SECS: u64 = 10 * 60;
/// The least and the most a buyer may allow per hour, in base units: a
/// cent, and a hundred dollars.
pub const MIN_SPEND_PER_HOUR: u64 = 10_000;
pub const MAX_SPEND_PER_HOUR: u64 = 100_000_000;
/// Meters one buyer may have waiting for their wallet at once.
pub const MAX_QUOTED_PER_BUYER: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MeterState {
    /// Waiting for the buyer's wallet to open the taps.
    Quoted,
    /// The taps are open; requests are served and billed.
    Open,
    /// No more requests. The taps are being closed and settled one last time.
    Ending,
    /// Every tap is closed and settled.
    Ended,
    /// The wallet never opened the taps.
    Lapsed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EndReason {
    /// The buyer stopped it.
    Buyer,
    /// A box in the group left, so the model cannot run on it any more.
    GroupLeft,
    /// The buyer's wallet closed a tap itself.
    TapClosed,
    /// The boxes picked for the model could not load it or keep it running.
    GroupFailed,
}

impl EndReason {
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Buyer => "You stopped it.",
            Self::GroupLeft => {
                "A box that ran this model left its group. Start the model again to use another group."
            }
            Self::TapClosed => "The wallet closed one of its taps.",
            Self::GroupFailed => {
                "The boxes picked for this model could not run it. Start it again to use other boxes."
            }
        }
    }
}

/// One buyer's pay-as-you-go use of one model on one network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meter {
    pub id: String,
    /// The buyer's appliance id.
    pub buyer: String,
    pub model: String,
    /// The group of boxes the model runs on for this meter.
    pub group: String,
    pub network: String,
    /// The wallet that opened the taps, once the edge has seen them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
    /// What the buyer allowed per hour, base units, over all its taps.
    pub spend_per_hour: u64,
    pub taps: Vec<String>,
    pub state: MeterState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<EndReason>,
    pub created_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opened_at: Option<u64>,
    #[serde(default)]
    pub requests: u64,
    #[serde(default)]
    pub tokens_in: u64,
    #[serde(default)]
    pub tokens_out: u64,
    /// Billed in all, millionths of a base unit.
    #[serde(default)]
    pub billed_e6: u64,
}

/// A transaction the edge sent for a tap and is following.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sent {
    /// What a settle bills, base units. Zero for a close.
    pub amount: u64,
    pub tx: String,
    pub sent_at: u64,
}

/// One seller's tap, as the edge keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tap {
    pub id: String,
    pub meter: String,
    pub buyer: String,
    pub seller: String,
    pub network: String,
    /// The seller's payout address the tap pays, as the quote named it.
    pub payee: String,
    /// The seller's share of every request, in millionths.
    pub share_ppm: u32,
    /// The most the escrow lets the edge bill per hour, base units.
    pub rate: u64,
    pub fee_bps: u32,
    /// The escrow has the tap.
    #[serde(default)]
    pub opened: bool,
    /// The escrow's `settledAt`: billing time starts from here.
    #[serde(default)]
    pub settled_at: u64,
    /// The escrow's `closedAt`, once closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_at: Option<u64>,
    /// Used and not yet settled, millionths of a base unit.
    #[serde(default)]
    pub accrued_e6: u64,
    /// Settled in all, base units, fee included.
    #[serde(default)]
    pub paid: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settle: Option<Sent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close: Option<Sent>,
    /// The tap is finished: closed and settled to its close.
    #[serde(default)]
    pub done: bool,
}

/// The pay-as-you-go part of a market ledger.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taps {
    #[serde(default)]
    pub meters: BTreeMap<String, Meter>,
    #[serde(default)]
    pub taps: BTreeMap<String, Tap>,
}

impl Taps {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.meters.is_empty() && self.taps.is_empty()
    }
}

/// A tap as the escrow records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainTap {
    /// The buyer's wallet, `0x` lowercase on EVM or base58 on Solana.
    pub buyer: [u8; 32],
    pub seller: [u8; 32],
    pub rate: u64,
    pub fee_bps: u32,
    pub settled_at: u64,
    pub closed_at: Option<u64>,
}

/// What the escrow holds for one wallet, read from the chain.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletView {
    /// Base units.
    pub balance: u64,
    /// What the wallet asked to withdraw.
    pub asked: u64,
    /// When it may take it, unix seconds; zero without an ask.
    pub not_before: u64,
}

/// One member of a quote: a seller, what they lend, and where they are paid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payee {
    pub seller: String,
    pub mib: u64,
    pub address: String,
}

/// Why a request is not served.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The balance cannot cover the request.
    Balance,
    /// The hour's limit is used up; it frees up as time passes.
    Rate,
    /// The meter is not open.
    Closed,
}

impl Refusal {
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Balance => {
                "the balance cannot cover this request; top it up, or ask for fewer tokens"
            }
            Self::Rate => {
                "this model has used what you allowed per hour; wait a little, or allow more"
            }
            Self::Closed => "this model is not running for you; start it again",
        }
    }
}

/// Split a million parts between the payees by the memory they lend. The
/// rounding remainder goes to the one lending most, so the shares always
/// add up to exactly a million.
#[must_use]
pub fn shares(payees: &[Payee]) -> Vec<u32> {
    let total: u128 = payees.iter().map(|p| u128::from(p.mib)).sum();
    if total == 0 {
        return vec![0; payees.len()];
    }
    let mut out: Vec<u32> = payees
        .iter()
        .map(|p| u32::try_from(u128::from(p.mib) * 1_000_000 / total).unwrap_or(0))
        .collect();
    let given: u32 = out.iter().sum();
    if let Some(big) = (0..payees.len()).max_by_key(|&i| (payees[i].mib, std::cmp::Reverse(i))) {
        out[big] += 1_000_000 - given;
    }
    out
}

/// Each tap's hourly rate: its share of what the buyer allowed, rounded up
/// so the taps together allow at least that much.
#[must_use]
pub fn rate_for(spend_per_hour: u64, share_ppm: u32) -> u64 {
    let r = (u128::from(spend_per_hour) * u128::from(share_ppm)).div_ceil(1_000_000);
    u64::try_from(r).unwrap_or(u64::MAX).max(1)
}

/// What a quote asks for.
#[derive(Debug, Clone)]
pub struct QuoteSpec<'a> {
    pub buyer: &'a str,
    pub model: &'a str,
    pub group: &'a str,
    pub network: &'a str,
    pub spend_per_hour: u64,
    pub fee_bps: u32,
    pub payees: &'a [Payee],
    pub now: u64,
}

/// Write down a meter and its taps, waiting for the wallet. `ids` makes one
/// fresh id per call: the meter's first, then one per tap.
///
/// # Errors
/// A static reason when the quote cannot be made.
pub fn quote(
    state: &mut Taps,
    spec: &QuoteSpec<'_>,
    mut ids: impl FnMut(&str) -> Option<String>,
) -> Result<String, &'static str> {
    if spec.payees.is_empty() || spec.payees.len() > MAX_TAPS {
        return Err("a model runs on one to sixteen boxes");
    }
    if !(MIN_SPEND_PER_HOUR..=MAX_SPEND_PER_HOUR).contains(&spec.spend_per_hour) {
        return Err("allow between one cent and a hundred dollars per hour");
    }
    let waiting = state
        .meters
        .values()
        .filter(|m| m.buyer == spec.buyer && m.state == MeterState::Quoted)
        .count();
    if waiting >= MAX_QUOTED_PER_BUYER {
        return Err("too many models are waiting for your wallet; finish or wait for one");
    }
    let id = ids("mtr").ok_or("no randomness")?;
    let split = shares(spec.payees);
    let mut taps = Vec::with_capacity(spec.payees.len());
    for (payee, share) in spec.payees.iter().zip(split) {
        let tap = ids("tap").ok_or("no randomness")?;
        state.taps.insert(
            tap.clone(),
            Tap {
                id: tap.clone(),
                meter: id.clone(),
                buyer: spec.buyer.to_string(),
                seller: payee.seller.clone(),
                network: spec.network.to_string(),
                payee: payee.address.clone(),
                share_ppm: share,
                rate: rate_for(spec.spend_per_hour, share),
                fee_bps: spec.fee_bps,
                opened: false,
                settled_at: 0,
                closed_at: None,
                accrued_e6: 0,
                paid: 0,
                settle: None,
                close: None,
                done: false,
            },
        );
        taps.push(tap);
    }
    state.meters.insert(
        id.clone(),
        Meter {
            id: id.clone(),
            buyer: spec.buyer.to_string(),
            model: spec.model.to_string(),
            group: spec.group.to_string(),
            network: spec.network.to_string(),
            wallet: None,
            spend_per_hour: spec.spend_per_hour,
            taps,
            state: MeterState::Quoted,
            reason: None,
            created_at: spec.now,
            opened_at: None,
            requests: 0,
            tokens_in: 0,
            tokens_out: 0,
            billed_e6: 0,
        },
    );
    Ok(id)
}

/// Check what the escrow holds against the quote and open the meter. Every
/// tap must be there, opened by one wallet, for the payee, rate and fee the
/// quote named. `wallet` renders a 32-byte key the way the network writes
/// addresses; `payee` turns a quoted address into the same 32 bytes.
///
/// # Errors
/// A static reason, with nothing changed.
pub fn confirm(
    state: &mut Taps,
    meter_id: &str,
    chain: &BTreeMap<String, ChainTap>,
    payee_key: impl Fn(&str) -> Option<[u8; 32]>,
    wallet: impl Fn(&[u8; 32]) -> String,
    now: u64,
) -> Result<(), &'static str> {
    let meter = state.meters.get(meter_id).ok_or("no such meter")?;
    match meter.state {
        MeterState::Quoted => {}
        MeterState::Open => return Ok(()),
        _ => return Err("this meter has ended; start the model again"),
    }
    let mut buyer: Option<[u8; 32]> = None;
    for id in &meter.taps {
        let tap = state.taps.get(id).ok_or("a tap of this meter is missing")?;
        let seen = chain
            .get(id)
            .ok_or("the escrow does not have every tap yet")?;
        if payee_key(&tap.payee) != Some(seen.seller) {
            return Err("a tap pays someone other than the box it was quoted for");
        }
        if seen.rate != tap.rate || seen.fee_bps != tap.fee_bps {
            return Err("a tap's rate or fee is not the quoted one");
        }
        if seen.closed_at.is_some() {
            return Err("a tap is already closed");
        }
        if *buyer.get_or_insert(seen.buyer) != seen.buyer {
            return Err("the taps were opened by more than one wallet");
        }
    }
    let wallet = buyer.map(|b| wallet(&b));
    let taps = meter.taps.clone();
    for id in &taps {
        if let (Some(tap), Some(seen)) = (state.taps.get_mut(id), chain.get(id)) {
            tap.opened = true;
            tap.settled_at = seen.settled_at;
        }
    }
    if let Some(m) = state.meters.get_mut(meter_id) {
        m.state = MeterState::Open;
        m.wallet = wallet;
        m.opened_at = Some(now);
    }
    Ok(())
}

/// What a tap may still be billed now without going over the escrow's cap,
/// millionths of a base unit. A settle on its way counts as landing now.
#[must_use]
pub fn tap_room(tap: &Tap, now: u64) -> u64 {
    let (since, owed) = match &tap.settle {
        Some(s) => (
            s.sent_at.max(tap.settled_at),
            tap.accrued_e6.saturating_sub(s.amount.saturating_mul(E6)),
        ),
        None => (tap.settled_at, tap.accrued_e6),
    };
    let end = tap.closed_at.unwrap_or(now).min(now);
    let elapsed = end
        .saturating_sub(since)
        .min(MAX_ACCRUAL_SECS)
        .saturating_sub(CLOCK_MARGIN_SECS);
    let cap = u128::from(tap.rate) * u128::from(elapsed) * u128::from(E6) / 3600;
    u64::try_from(cap).unwrap_or(u64::MAX).saturating_sub(owed)
}

/// What the buyer's wallet still has on `network` once everything used and
/// not yet settled is taken off, and what it asked to withdraw. Millionths.
#[must_use]
pub fn funds(state: &Taps, wallet: &str, network: &str, view: &WalletView) -> u64 {
    let owed: u64 = state
        .meters
        .values()
        .filter(|m| m.network == network && m.wallet.as_deref() == Some(wallet))
        .flat_map(|m| m.taps.iter())
        .filter_map(|id| state.taps.get(id))
        .map(|t| t.accrued_e6)
        .fold(0, u64::saturating_add);
    view.balance
        .saturating_sub(view.asked)
        .saturating_mul(E6)
        .saturating_sub(owed)
}

/// The most one request on `meter_id` may cost now, millionths: what the
/// wallet can cover, and what every tap can still be billed for its share.
///
/// # Errors
/// Why nothing may be served.
pub fn headroom(state: &Taps, meter_id: &str, view: &WalletView, now: u64) -> Result<u64, Refusal> {
    headroom_beside(state, meter_id, view, 0, now)
}

/// [`headroom`] with `held` millionths of the same wallet already promised
/// to requests still running on its other meters.
///
/// # Errors
/// Why nothing may be served.
pub fn headroom_beside(
    state: &Taps,
    meter_id: &str,
    view: &WalletView,
    held: u64,
    now: u64,
) -> Result<u64, Refusal> {
    let meter = state.meters.get(meter_id).ok_or(Refusal::Closed)?;
    if meter.state != MeterState::Open {
        return Err(Refusal::Closed);
    }
    let wallet = meter.wallet.as_deref().ok_or(Refusal::Closed)?;
    let money = funds(state, wallet, &meter.network, view).saturating_sub(held);
    let mut room = money;
    for id in &meter.taps {
        let tap = state.taps.get(id).ok_or(Refusal::Closed)?;
        if tap.closed_at.is_some() || tap.close.is_some() {
            return Err(Refusal::Closed);
        }
        if tap.share_ppm == 0 {
            continue;
        }
        let total = u128::from(tap_room(tap, now)) * 1_000_000 / u128::from(tap.share_ppm);
        room = room.min(u64::try_from(total).unwrap_or(u64::MAX));
    }
    if money == 0 {
        return Err(Refusal::Balance);
    }
    if room == 0 {
        return Err(Refusal::Rate);
    }
    Ok(room)
}

/// What `tokens_in` and `tokens_out` cost at prices in base units per million
/// tokens, millionths of a base unit.
#[must_use]
pub fn cost_e6(tokens_in: u64, tokens_out: u64, price_in: u64, price_out: u64) -> u64 {
    tokens_in
        .saturating_mul(price_in)
        .saturating_add(tokens_out.saturating_mul(price_out))
}

/// Bill one served request: `cost` millionths split between the meter's
/// taps by their shares, rounded so the parts add up to `cost`.
pub fn bill(state: &mut Taps, meter_id: &str, cost: u64, tokens_in: u64, tokens_out: u64) {
    let Some(meter) = state.meters.get_mut(meter_id) else {
        return;
    };
    meter.requests += 1;
    meter.tokens_in = meter.tokens_in.saturating_add(tokens_in);
    meter.tokens_out = meter.tokens_out.saturating_add(tokens_out);
    meter.billed_e6 = meter.billed_e6.saturating_add(cost);
    let ids = meter.taps.clone();
    let mut left = cost;
    let last = ids.len().saturating_sub(1);
    for (n, id) in ids.iter().enumerate() {
        let Some(tap) = state.taps.get_mut(id) else {
            continue;
        };
        let part = if n == last {
            left
        } else {
            let p = u128::from(cost) * u128::from(tap.share_ppm) / 1_000_000;
            u64::try_from(p).unwrap_or(0).min(left)
        };
        left -= part;
        tap.accrued_e6 = tap.accrued_e6.saturating_add(part);
    }
}

/// A settle the edge should send now: the tap and what it bills, base units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Due {
    pub tap: String,
    pub amount: u64,
}

/// Taps worth settling now. `every` is the network's cadence, `at` the
/// amount that settles at once (zero for any amount); a closed tap, a meter
/// that is ending and a wallet that asked to withdraw settle at once.
/// Nothing is ever billed past what the wallet holds.
#[must_use]
pub fn due(
    state: &Taps,
    now: u64,
    network: &str,
    every: u64,
    at: u64,
    views: &BTreeMap<String, WalletView>,
) -> Vec<Due> {
    let mut out = Vec::new();
    let mut spent: BTreeMap<&str, u64> = BTreeMap::new();
    for tap in state.taps.values() {
        if tap.network != network || !tap.opened || tap.done || tap.settle.is_some() {
            continue;
        }
        let Some(meter) = state.meters.get(&tap.meter) else {
            continue;
        };
        let Some(wallet) = meter.wallet.as_deref() else {
            continue;
        };
        let amount = tap.accrued_e6 / E6;
        if amount == 0 {
            continue;
        }
        let view = views.get(wallet).copied().unwrap_or_default();
        let urgent = tap.closed_at.is_some() || meter.state != MeterState::Open || view.asked > 0;
        let old = now.saturating_sub(tap.settled_at) >= every;
        if !(urgent || old || (at > 0 && amount >= at)) {
            continue;
        }
        // The escrow's cap, with the edge's own margin.
        let end = tap.closed_at.unwrap_or(now).min(now);
        let elapsed = end.saturating_sub(tap.settled_at).min(MAX_ACCRUAL_SECS);
        let cap =
            u64::try_from(u128::from(tap.rate) * u128::from(elapsed) / 3600).unwrap_or(u64::MAX);
        let used = spent.entry(wallet).or_default();
        let left = view.balance.saturating_sub(*used);
        let amount = amount.min(cap).min(left);
        if amount == 0 {
            continue;
        }
        *used += amount;
        out.push(Due {
            tap: tap.id.clone(),
            amount,
        });
    }
    out
}

/// A settle of `amount` landed: the escrow now says the tap was settled to
/// `settled_at`.
pub fn settled(state: &mut Taps, tap_id: &str, amount: u64, settled_at: u64) {
    if let Some(tap) = state.taps.get_mut(tap_id) {
        tap.accrued_e6 = tap.accrued_e6.saturating_sub(amount.saturating_mul(E6));
        tap.paid = tap.paid.saturating_add(amount);
        tap.settled_at = tap.settled_at.max(settled_at);
        tap.settle = None;
        finish_if_done(tap);
    }
}

/// The escrow recorded the tap closed at `closed_at`.
pub fn closed(state: &mut Taps, tap_id: &str, closed_at: u64) {
    let Some(tap) = state.taps.get_mut(tap_id) else {
        return;
    };
    tap.closed_at = Some(tap.closed_at.map_or(closed_at, |c| c.min(closed_at)));
    tap.close = None;
    let meter = tap.meter.clone();
    finish_if_done(tap);
    if let Some(m) = state.meters.get_mut(&meter) {
        if m.state == MeterState::Open {
            m.state = MeterState::Ending;
            m.reason.get_or_insert(EndReason::TapClosed);
        }
    }
}

/// A closed tap is done once nothing more can be billed on it: it is settled
/// to its close, or what it still owes is under a base unit, or its cap is
/// spent.
fn finish_if_done(tap: &mut Tap) {
    let Some(closed_at) = tap.closed_at else {
        return;
    };
    if tap.settle.is_some() {
        return;
    }
    if tap.settled_at >= closed_at || tap.accrued_e6 < E6 {
        tap.done = true;
    }
}

/// Stop serving a meter: its taps are to be closed and settled one last
/// time. Returns whether anything changed.
pub fn end(state: &mut Taps, meter_id: &str, reason: EndReason) -> bool {
    let Some(m) = state.meters.get_mut(meter_id) else {
        return false;
    };
    match m.state {
        MeterState::Open => {
            m.state = MeterState::Ending;
            m.reason = Some(reason);
            true
        }
        MeterState::Quoted => {
            m.state = MeterState::Lapsed;
            m.reason = Some(reason);
            true
        }
        _ => false,
    }
}

/// The buyer stops a quote its wallet opened only in part, for example a
/// Solana quote whose later batch the wallet refused. `chain` is what the
/// escrow holds of the quote's taps under `wallet`. The taps it holds are
/// marked opened, so the edge closes them; the rest are done. The meter
/// keeps the wallet either way, so the balance it topped up stays in view.
/// Returns whether anything changed: false unless the meter is quoted.
pub fn end_quoted(
    state: &mut Taps,
    meter_id: &str,
    chain: &BTreeMap<String, ChainTap>,
    wallet: &str,
) -> bool {
    let Some(m) = state.meters.get(meter_id) else {
        return false;
    };
    if m.state != MeterState::Quoted {
        return false;
    }
    let taps = m.taps.clone();
    for id in &taps {
        let Some(tap) = state.taps.get_mut(id) else {
            continue;
        };
        match chain.get(id) {
            Some(seen) => {
                tap.opened = true;
                tap.settled_at = seen.settled_at;
                tap.closed_at = seen.closed_at;
                finish_if_done(tap);
            }
            None => tap.done = true,
        }
    }
    let Some(m) = state.meters.get_mut(meter_id) else {
        return false;
    };
    m.state = if chain.is_empty() {
        MeterState::Lapsed
    } else {
        MeterState::Ending
    };
    m.reason = Some(EndReason::Buyer);
    m.wallet = Some(wallet.to_string());
    true
}

/// Taps of ending meters still open on the chain, for the edge to close.
#[must_use]
pub fn to_close(state: &Taps, network: &str) -> Vec<String> {
    state
        .meters
        .values()
        .filter(|m| m.state == MeterState::Ending && m.network == network)
        .flat_map(|m| m.taps.iter())
        .filter_map(|id| state.taps.get(id))
        .filter(|t| t.opened && t.closed_at.is_none() && t.close.is_none())
        .map(|t| t.id.clone())
        .collect()
}

/// Lapse quotes the wallet never opened, and end meters whose taps are all
/// done. Returns the meters that changed.
pub fn tidy(state: &mut Taps, now: u64) -> Vec<String> {
    let mut changed = Vec::new();
    for m in state.meters.values_mut() {
        match m.state {
            MeterState::Quoted if now >= m.created_at.saturating_add(QUOTE_SECS) => {
                m.state = MeterState::Lapsed;
                changed.push(m.id.clone());
            }
            MeterState::Ending
                if m.taps
                    .iter()
                    .all(|id| state.taps.get(id).is_none_or(|t| t.done)) =>
            {
                m.state = MeterState::Ended;
                changed.push(m.id.clone());
            }
            _ => {}
        }
    }
    changed
}

/// The buyer's open meter for `model`, if any.
#[must_use]
pub fn open_meter<'a>(state: &'a Taps, buyer: &str, model: &str) -> Option<&'a Meter> {
    state
        .meters
        .values()
        .find(|m| m.buyer == buyer && m.model == model && m.state == MeterState::Open)
}

/// Whether a group still has a meter that is waiting, open or settling.
#[must_use]
pub fn group_in_use(state: &Taps, group: &str) -> bool {
    state
        .meters
        .values()
        .any(|m| m.group == group && matches!(m.state, MeterState::Quoted | MeterState::Open))
}

/// What a seller earned from taps: paid out, and used but not yet settled,
/// both base units before the fee.
#[must_use]
pub fn earned(state: &Taps, seller: &str) -> (u64, u64) {
    state
        .taps
        .values()
        .filter(|t| t.seller == seller)
        .fold((0, 0), |(paid, owed), t| {
            (
                paid.saturating_add(t.paid),
                owed.saturating_add(t.accrued_e6 / E6),
            )
        })
}

#[cfg(test)]
mod tests;
