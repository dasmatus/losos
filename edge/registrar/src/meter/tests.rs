use super::*;

mod billing;
mod quotes;
mod settling;

/// The times these tests run at, in seconds.
#[derive(Clone, Copy)]
#[repr(u64)]
enum Clock {
    Now = 1_800_000_000,
    Hour = 3600,
}

impl Clock {
    fn secs(self) -> u64 {
        self as u64
    }
}

fn payees(mibs: &[u64]) -> Vec<Payee> {
    mibs.iter()
        .enumerate()
        .map(|(n, mib)| Payee {
            seller: format!("box{n}"),
            mib: *mib,
            address: format!("0x{n:040x}"),
        })
        .collect()
}

fn key_of(address: &str) -> Option<[u8; 32]> {
    let n = u8::from_str_radix(address.trim_start_matches("0x"), 16).ok()?;
    let mut k = [0u8; 32];
    k[31] = n;
    Some(k)
}

fn ids() -> impl FnMut(&str) -> Option<String> {
    let mut n = 0;
    move |p: &str| {
        n += 1;
        Some(format!("{p}_{n}"))
    }
}

fn spec(payees: &[Payee], spend: u64) -> QuoteSpec<'_> {
    let now = Clock::Now.secs();
    QuoteSpec {
        buyer: "buyer",
        model: "big",
        group: "grp_1",
        network: "base",
        spend_per_hour: spend,
        fee_bps: 400,
        payees,
        now,
    }
}

/// A ledger with one open meter on three boxes, settled to `now`.
fn open(spend: u64) -> (Taps, String) {
    let now = Clock::Now.secs();
    let p = payees(&[16_384, 8_192, 8_192]);
    let mut state = Taps::default();
    let id = quote(&mut state, &spec(&p, spend), ids()).unwrap();
    let chain = chain_of(&state, &id, 7);
    confirm(&mut state, &id, &chain, key_of, |_| "0xwallet".into(), now).unwrap();
    (state, id)
}

fn chain_of(state: &Taps, meter: &str, wallet: u8) -> BTreeMap<String, ChainTap> {
    let now = Clock::Now.secs();
    state.meters[meter]
        .taps
        .iter()
        .map(|id| {
            let t = &state.taps[id];
            let mut buyer = [0u8; 32];
            buyer[0] = wallet;
            (
                id.clone(),
                ChainTap {
                    buyer,
                    seller: key_of(&t.payee).unwrap(),
                    rate: t.rate,
                    fee_bps: t.fee_bps,
                    settled_at: now,
                    closed_at: None,
                },
            )
        })
        .collect()
}

fn rich() -> WalletView {
    WalletView {
        balance: 50_000_000,
        asked: 0,
        not_before: 0,
    }
}
