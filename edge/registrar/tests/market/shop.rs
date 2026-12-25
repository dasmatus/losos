//! A market edge that sells storage on a mesh stand-in.

use std::time::Duration;

use serde_json::{json, Value};

use super::common::{Edge, Mesh, MeshFixture};
use super::{browse, buyer_account, tenants, Net};

#[derive(losos_fields::Fields)]
#[fields(get, edit(mesh, edge))]
pub(crate) struct Shop {
    net: Net,
    mesh: Mesh,
    edge: Edge,
}

impl Shop {
    /// An edge whose sold servers answer when `up`.
    pub(crate) async fn open(tag: &str, up: bool) -> Self {
        let ledger = json!({ "sellers": {}, "listings": {}, "orders": {} });
        Self::on(tag, Mesh::start(up).await, &ledger, None).await
    }

    /// As [`Shop::open`], on a `mesh` and a `ledger` made before, and with the seconds of silence
    /// after which a buyer is paid back.
    pub(crate) async fn on(tag: &str, mesh: Mesh, ledger: &Value, silence: Option<u64>) -> Self {
        let net = Net::start().await;
        let on_mesh = mesh.options();
        let edge = Edge::start_market_state_tweaked(
            tag,
            &tenants(),
            &net.base,
            MeshFixture::default(),
            &[("seller-box", true)],
            ledger,
            move |opts, _| {
                on_mesh(opts);
                if let Some(silence) = silence {
                    let market = opts.market_mut().as_mut().expect("the market is on");
                    market.set_offline_refund_secs(silence);
                }
            },
        )
        .await;
        Self { net, mesh, edge }
    }

    /// Ten GiB all sold to an order whose month ran out long ago, at `stage`,
    /// its door still on record under `key`.
    pub(crate) fn lapsed(stage: &str, key: &str) -> Value {
        let order = json!({
            "id": "ord_01d", "listing_id": "lst_old", "buyer": "buyer-box",
            "seller": "seller-box", "kind": "storage", "quantity": 10,
            "unit_price": 100, "amount": 1000, "fee": 40, "currency": "usd",
            "status": "paid", "created_at": 0, "paid_at": 0, "expires_at": 1,
            "storage": {
                "berth": { "slot": 0, "edge_port": 25000 },
                "stage": stage,
                "answered": true,
            },
        });
        json!({
            "sellers": { "seller-box": {
                "payout": "0x7777777777777777777777777777777777777777",
            }},
            "listings": { "lst_old": {
                "id": "lst_old", "seller": "seller-box", "kind": "storage",
                "unit_price": 100, "capacity": 10, "active": true, "created_at": 0,
            }},
            "orders": { "ord_01d": order },
            "doors": { "ord_01d": { "key": key, "upstream": "ab".repeat(32) } },
        })
    }

    /// The service of that order, still on the mesh.
    pub(crate) fn lapsed_service() -> Value {
        json!({
            "Name": "rest-ord-01d",
            "Mode": { "Replicated": { "Replicas": 1 } },
            "TaskTemplate": {},
        })
    }

    /// How many units each listing on the shelf has left.
    pub(crate) async fn shelf(&self) -> Vec<u64> {
        let (_, offers) = browse(&self.edge).await;
        let offers = offers.as_array().expect("a list").iter();
        offers
            .filter_map(|item| item["available"].as_u64())
            .collect()
    }

    /// The buyer's account once its first purchase is as `when` wants it.
    pub(crate) async fn bought(&self, what: &str, when: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..200 {
            let account = buyer_account(&self.edge).await;
            if when(&account["purchases"][0]) {
                return account;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("timed out waiting for {what}");
    }

    /// The buyer's account once the storage it bought answered.
    pub(crate) async fn delivered(&self) -> Value {
        self.bought("the storage", |order| !order["volume"].is_null())
            .await
    }

    pub(crate) async fn close(self) {
        self.edge.shutdown().await;
        drop(self.net);
    }
}
