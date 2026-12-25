//! An escrow kept in memory, for the tap tests.

use super::*;

/// An escrow kept in memory, with the contract's rules: a tap is kept
/// under the wallet that opened it and its id.
#[derive(Default, losos_fields::Fields)]
#[fields(get(taps, asks, refused))]
pub(super) struct MemoryEscrow {
    taps: StdMutex<BTreeMap<([u8; 32], String), ChainTap>>,
    balances: StdMutex<BTreeMap<[u8; 32], u64>>,
    asks: StdMutex<BTreeMap<[u8; 32], (u64, u64)>>,
    /// Paid out: seller keys and the treasury (all ones).
    paid: StdMutex<BTreeMap<[u8; 32], u64>>,
    refused: StdMutex<Vec<String>>,
    sends: StdMutex<u32>,
}

pub(super) fn key(address: &str) -> [u8; 32] {
    crate::evm_tx::address_word(crate::stablecoin::address_bytes(address).unwrap())
}

pub(super) fn treasury() -> [u8; 32] {
    [1; 32]
}

impl MemoryEscrow {
    pub(super) fn top_up(&self, wallet: &str, amount: u64) {
        *self
            .balances
            .lock()
            .unwrap()
            .entry(key(wallet))
            .or_default() += amount;
    }
    pub(super) fn balance(&self, wallet: &str) -> u64 {
        self.balances
            .lock()
            .unwrap()
            .get(&key(wallet))
            .copied()
            .unwrap_or(0)
    }
    pub(super) fn paid(&self, who: [u8; 32]) -> u64 {
        self.paid.lock().unwrap().get(&who).copied().unwrap_or(0)
    }
    /// `openTaps` as `wallet` signs it, with the quote's sellers and
    /// rates unless the test changes them.
    pub(super) fn open(&self, wallet: &str, q: &TapQuote, tweak: impl Fn(usize, &mut ChainTap)) {
        let now = now_secs();
        let mut taps = self.taps.lock().unwrap();
        for (n, t) in q.taps.iter().enumerate() {
            let mut ct = ChainTap::build()
                .buyer(key(wallet))
                .seller(key(&t.seller))
                .rate(t.rate.parse().unwrap())
                .fee_bps(q.fee_bps)
                .settled_at(now - meter::HEADSTART_SECS)
                .closed_at(None)
                .done();
            tweak(n, &mut ct);
            taps.insert((ct.buyer(), t.id.clone()), ct);
        }
    }
    pub(super) fn backdate(&self, secs: u64) {
        for t in self.taps.lock().unwrap().values_mut() {
            *t.settled_at_mut() -= secs;
            if let Some(c) = t.closed_at_mut().as_mut() {
                *c -= secs;
            }
        }
    }
    pub(super) fn buyer_close(&self, tap: &str) {
        let mut taps = self.taps.lock().unwrap();
        let t = taps.get_mut(&(key(wallet()), tap.to_string())).unwrap();
        t.set_closed_at(Some(now_secs().max(t.settled_at())));
    }
}

impl TapChain for MemoryEscrow {
    fn tap_key(&self, _: &str, tap: &str) -> Option<[u8; 32]> {
        Some(crate::stablecoin::order_id_hash(tap))
    }
    fn payee_key(&self, _: &str, address: &str) -> Option<[u8; 32]> {
        crate::stablecoin::address_bytes(address).map(crate::evm_tx::address_word)
    }
    fn wallet_name(&self, _: &str, key: &[u8; 32]) -> String {
        format!("0x{}", crate::identity::to_hex(&key[12..]))
    }
    fn read_tap<'a>(
        &'a self,
        _: &'a str,
        wallet: &'a str,
        tap: &'a str,
    ) -> ChainFuture<'a, Option<ChainTap>> {
        let t = self
            .taps
            .lock()
            .unwrap()
            .get(&(key(wallet), tap.to_string()))
            .copied();
        Box::pin(async move { Ok(t) })
    }
    fn read_wallet<'a>(&'a self, _: &'a str, wallet: &'a str) -> ChainFuture<'a, WalletView> {
        let k = key(wallet);
        let balance = self.balances.lock().unwrap().get(&k).copied().unwrap_or(0);
        let (asked, not_before) = self.asks.lock().unwrap().get(&k).copied().unwrap_or((0, 0));
        Box::pin(async move {
            Ok(WalletView::build()
                .balance(balance)
                .asked(asked)
                .not_before(not_before)
                .done())
        })
    }
    fn settle<'a>(
        &'a self,
        _: &'a str,
        wallet: &'a str,
        tap: &'a str,
        amount: u64,
        _: bool,
    ) -> ChainFuture<'a, String> {
        *self.sends.lock().unwrap() += 1;
        let refuse = |why: &str| {
            self.refused.lock().unwrap().push(format!("{tap}: {why}"));
            Err(MarketError::Conflict("the escrow refused the call"))
        };
        let now = now_secs();
        let mut taps = self.taps.lock().unwrap();
        let result = match taps.get_mut(&(key(wallet), tap.to_string())) {
            None => refuse("no tap"),
            Some(t) => {
                let end = t.closed_at().unwrap_or(now);
                let cap = t.rate()
                    * (end.saturating_sub(t.settled_at())).min(meter::MAX_ACCRUAL_SECS)
                    / 3600;
                let mut balances = self.balances.lock().unwrap();
                let balance = balances.entry(t.buyer()).or_default();
                if amount == 0 {
                    refuse("zero")
                } else if end <= t.settled_at() {
                    refuse("too early")
                } else if amount > cap {
                    refuse("over cap")
                } else if amount > *balance {
                    refuse("over balance")
                } else {
                    *balance -= amount;
                    t.set_settled_at(end);
                    let fee = amount * u64::from(t.fee_bps()) / 10_000;
                    let mut paid = self.paid.lock().unwrap();
                    *paid.entry(treasury()).or_default() += fee;
                    *paid.entry(t.seller()).or_default() += amount - fee;
                    Ok(format!("0xsettle{tap}{amount}"))
                }
            }
        };
        Box::pin(async move { result })
    }
    fn close<'a>(
        &'a self,
        _: &'a str,
        wallet: &'a str,
        tap: &'a str,
        _: bool,
    ) -> ChainFuture<'a, String> {
        let now = now_secs();
        let mut taps = self.taps.lock().unwrap();
        let result = match taps.get_mut(&(key(wallet), tap.to_string())) {
            Some(t) if t.closed_at().is_none() => {
                t.set_closed_at(Some(now.max(t.settled_at())));
                Ok(format!("0xclose{tap}"))
            }
            _ => Err(MarketError::Conflict("the escrow refused the call")),
        };
        Box::pin(async move { result })
    }
}
