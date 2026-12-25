//! What the owner can ask the market, one of each.

use losos_jobs::Ask;
use serde_json::json;

use crate::market::{ChatAsk, Compute, Op};

/// One of every operation, with every key it can send, and the ones that can
/// leave keys out again without them.
pub(super) struct Samples;

impl Samples {
    fn text(given: &str) -> String {
        given.to_string()
    }

    /// `all` picks the operation with its optional keys.
    fn maybe(all: bool, given: &str) -> Option<String> {
        all.then(|| given.to_string())
    }

    pub(super) fn plain() -> Vec<Op> {
        let job = || Self::text("rent-0a1b");
        vec![
            Op::Browse,
            Op::Account,
            Op::Release,
            Op::Domains,
            Op::Deregister,
            Op::Hardware,
            Op::VmImages,
            Op::VmStatus,
            Op::Compute(Compute::Jobs),
            Op::Compute(Compute::Logs { job: job() }),
            Op::Compute(Compute::Stop { job: job() }),
        ]
    }

    pub(super) fn trades(all: bool) -> Vec<Op> {
        let (order_id, listing_id) = (Self::text("ord_ab12"), Self::text("lst_ab12"));
        let network = Self::maybe(all, "base-sepolia");
        let box_uuid = Self::maybe(all, "3f2b8c1e-7a4d-4e9b-9c15-0d6a2b7e4f31");
        vec![
            Op::List {
                kind: Self::text("storage"),
                unit_price: 100,
                capacity: 10,
            },
            Op::Close {
                listing_id: listing_id.clone(),
            },
            Op::Order {
                listing_id: listing_id.clone(),
                quantity: 3,
            },
            Op::Payout {
                address: Self::text("0xab"),
                signature: Self::text("0xcd"),
                family: Self::maybe(all, "evm"),
                box_uuid: box_uuid.clone(),
            },
            Op::CoinKey {
                coin: Self::text("xmr"),
                key: Self::text("4"),
                view_key: Self::maybe(all, "00"),
                box_uuid,
            },
            Op::CoinPay {
                order_id: order_id.clone(),
                coin: Self::text("btc"),
            },
            Op::Confirm {
                order_id: order_id.clone(),
                tx: Self::text("0xab"),
                network: network.clone(),
            },
            Op::StorageDoor {
                order_id,
                door: Self::text("ab"),
            },
            Op::FeePay {
                tx: Self::text("0xab"),
                network: network.clone(),
            },
            Op::Rpc {
                method: Self::text("eth_call"),
                params: Self::text(r#"[{"to":"0x1","data":null},"latest",7,[true]]"#),
                network,
            },
        ]
    }

    pub(super) fn escrow() -> Vec<Op> {
        let mut evm = json!({ "network": "base", "refund": 5_000_000, "signature": "0x" });
        let mut solana = evm.clone();
        evm["deposit"] = json!(7);
        solana["account"] = json!("9W");
        vec![
            Op::EscrowDecisions {
                evm: Self::text("0xab"),
                solana: Self::text("9W"),
            },
            Op::EscrowSign(evm),
            Op::EscrowSign(solana),
        ]
    }

    pub(super) fn goods(all: bool) -> Vec<Op> {
        let ship =
            json!({ "name": "J", "street": "S 1", "city": "C", "postal": "1", "country": "SK" });
        let cart =
            json!({ "items": [{ "sku": "box", "quantity": 3 }], "ship": ship, "from": "0xab" });
        let domain = Self::text("cloud.example.org");
        vec![
            Op::HardwareOrder(serde_json::from_value(cart).unwrap()),
            Op::HardwarePay {
                order_id: Self::text("hw_0a"),
                tx: Self::text("0xab"),
                network: Self::maybe(all, "base"),
            },
            Op::DomainAdd {
                domain: domain.clone(),
            },
            Op::DomainRemove { domain },
            Op::DomainWallet {
                address: Self::maybe(all, "0xab"),
                signature: Self::maybe(all, "0xcd"),
            },
            Op::VmOrder {
                listing_id: Self::text("lst_1"),
                quantity: 2,
                image: Self::text("ubuntu-24.04"),
                name: Self::text("web"),
                user_data: Self::maybe(all, "#cloud-config\n"),
            },
            Op::VmTicket {
                name: Self::text("mine"),
                efi: all,
            },
            Op::VmRemove {
                upload_id: Self::text("upl_0a"),
            },
            Op::Onramp {
                address: Self::text("0xab"),
                euros: Self::text("25.00"),
            },
            Op::OnrampStatus {
                order_id: Self::text("onr_1"),
            },
        ]
    }

    pub(super) fn models(all: bool) -> Vec<Op> {
        let meter = || Self::text("mtr_0a");
        let network = Self::maybe(all, "base");
        vec![
            Op::LlmModels {
                network: network.clone(),
            },
            Op::TapQuote {
                model: Self::text("stories"),
                network,
                spend_per_hour: 1_000_000,
            },
            Op::TapConfirm {
                meter: meter(),
                wallet: Self::text("0xab"),
            },
            Op::TapStop {
                meter: meter(),
                wallet: Self::maybe(all, "0xab"),
            },
            Op::LlmChat(
                ChatAsk::build()
                    .meter(meter())
                    .messages(vec![(Self::text("user"), Self::text("hi"))])
                    .max_tokens(Some(8))
                    .temperature(None)
                    .top_p(None)
                    .stop(Vec::new())
                    .done(),
            ),
            Op::Compute(Compute::Rent {
                ask: Ask::build()
                    .image(Self::text("alpine@sha256:0"))
                    .vcpu(1)
                    .memory_mib(512)
                    .max_seconds(60)
                    .command(if all {
                        vec![Self::text("true")]
                    } else {
                        vec![]
                    })
                    .done(),
                paid: all,
            }),
        ]
    }
}
