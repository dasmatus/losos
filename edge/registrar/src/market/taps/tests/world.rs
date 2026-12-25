//! An edge with two lending boxes and one buyer.

mod scratch;

use scratch::Scratch;

use super::*;

#[derive(losos_fields::Fields)]
#[fields(get(market, chain, heads, inference, lenders), edit(lenders))]
pub(super) struct World {
    _dir: Scratch,
    market: Market,
    chain: Arc<MemoryEscrow>,
    heads: Arc<FakeHeads>,
    inference: Inference,
    lenders: Vec<(String, u16, u64)>,
}

/// An edge with two boxes lending 8 and 24 GiB, a 32 GiB model, and a
/// buyer with nothing in the escrow yet.
pub(super) async fn world() -> World {
    let dir = Scratch::new();
    let mut st = MarketState::default();
    for n in 0..3u8 {
        st.sellers.insert(
            format!("seller-{n}"),
            Seller {
                box_uuid: None,
                payout: Some(seller_address(n)),
                payout_solana: None,
            },
        );
    }
    st.mode = Some(Mode::Test);
    let file = dir.path().join("market.json");
    std::fs::write(
        dir.path().join("market-test.json"),
        serde_json::to_vec(&st).unwrap(),
    )
    .unwrap();
    let chain = Arc::new(MemoryEscrow::default());
    let market = Market::open(MarketOpts {
        state_file: file.to_string_lossy().into_owned(),
        currency: "usd".into(),
        fee_bps: 400,
        storage: crate::storage::Links::default(),
        hardware_catalogue: None,
        vms: None,
        usdc: usdc(),
        btc: None,
        xmr: None,
        zec: None,
        coin_fee_limit: DEFAULT_COIN_FEE_LIMIT,
        offline_refund_secs: crate::slots::DEFAULT_OFFLINE_SECS,
        direct_pay: false,
    })
    .await
    .unwrap()
    .with_tap_chain(chain.clone());
    let models = dir.path().join("models.json");
    std::fs::write(
        &models,
        serde_json::to_vec(&json!([{
            "id": "big", "name": "Big model", "file": "/models/big.gguf",
            "needMiB": 32768, "context": 4096,
            "priceIn": price_in(), "priceOut": price_out(), "licence": "test"
        }]))
        .unwrap(),
    )
    .unwrap();
    let heads = Arc::new(FakeHeads::new());
    let inference = Inference::open(
        InferenceOpts::build()
            .models_file(models.to_string_lossy().into_owned())
            .port_range((23000, 23100))
            .env_dir("/nonexistent".into())
            .socket_dir("/nonexistent".into())
            .done(),
        (20000, 20100),
        dir.path().join("inference.json"),
        heads.clone(),
    )
    .await
    .unwrap();
    World {
        _dir: dir,
        market,
        chain,
        heads,
        inference,
        lenders: vec![
            ("seller-0".into(), 20000, 8192),
            ("seller-1".into(), 20001, 24576),
        ],
    }
}

impl World {
    pub(super) async fn quote(&self, spend: u64) -> Result<TapQuote, MarketError> {
        self.market
            .tap_quote(&self.inference, &self.lenders, buyer(), "big", None, spend)
            .await
    }

    /// Quoted, opened by the wallet with `balance`, confirmed, and the
    /// group's head loaded.
    pub(super) async fn open(&self, spend: u64, balance: u64) -> String {
        let q = self.quote(spend).await.unwrap();
        self.chain.top_up(wallet(), balance);
        self.chain.open(wallet(), &q, |_, _| {});
        assert_eq!(
            self.market
                .tap_confirm(buyer(), &q.meter, wallet())
                .await
                .unwrap(),
            MeterState::Open
        );
        self.groups_pass().await;
        q.meter
    }

    pub(super) async fn groups_pass(&self) {
        let in_use = self.market.groups_in_use().await;
        for b in self
            .inference
            .pass(&self.lenders, |g| in_use.contains(g))
            .await
        {
            self.market.end_group(b.group(), b.reason()).await;
        }
    }

    pub(super) async fn ask(
        &self,
        meter: &str,
        text: &str,
        max: u64,
    ) -> Result<Value, MarketError> {
        self.market
            .tap_chat(
                &self.inference,
                buyer(),
                meter,
                &json!({"messages": [{"role": "user", "content": text}], "maxTokens": max}),
            )
            .await
    }

    pub(super) async fn taps(&self) -> meter::Taps {
        self.market.state.lock().await.taps.clone()
    }

    /// Let `secs` go by for the ledger, the escrow and the groups.
    pub(super) async fn later(&self, secs: u64) {
        let mut state = self.market.state.lock().await;
        for m in state.taps.meters_mut().values_mut() {
            *m.created_at_mut() -= secs;
            if let Some(o) = m.opened_at_mut().as_mut() {
                *o -= secs;
            }
        }
        for t in state.taps.taps_mut().values_mut() {
            t.set_settled_at(t.settled_at().saturating_sub(secs));
            if let Some(c) = t.closed_at_mut().as_mut() {
                *c -= secs;
            }
            if let Some(sent) = t.settle_mut() {
                *sent.at_mut() -= secs;
            }
            if let Some(sent) = t.close_mut() {
                *sent.at_mut() -= secs;
            }
        }
        drop(state);
        self.chain.backdate(secs);
        self.inference.backdate(secs).await;
        if let Ok(mut c) = self.market.taps_live.wallets.lock() {
            c.clear();
        }
        if let Ok(mut c) = self.market.taps_live.checked.lock() {
            c.clear();
        }
    }
}
