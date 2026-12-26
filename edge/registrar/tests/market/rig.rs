//! A market edge that sells machines, with a stand-in for each service it
//! talks to: the chain, the mesh and its Docker.

use std::time::Duration;

use serde_json::{json, Value};

use super::common::engine_stub::EngineStub;
use super::common::{Edge, KubeStub, MeshFixture, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use super::{buyer_account, parse, Net};

/// A market edge whose mesh runs machines, and everything it talks to.
pub(crate) struct Rig {
    pub(crate) net: Net,
    pub(crate) kube: KubeStub,
    pub(crate) engine: EngineStub,
    pub(crate) edge: Edge,
}

impl Rig {
    /// The names machines are published under.
    pub(crate) fn domain() -> &'static str {
        "vms.example.test"
    }

    pub(crate) async fn start(tag: &str, max_upload: u64) -> Self {
        Self::seeded(tag, max_upload, None, Vec::new()).await
    }

    /// An edge whose market already holds `ledger` and whose Swarm already
    /// runs `services`.
    pub(crate) async fn seeded(
        tag: &str,
        max_upload: u64,
        ledger: Option<Value>,
        services: Vec<Value>,
    ) -> Self {
        let net = Net::start().await;
        let kube = KubeStub::start(200).await;
        let edge = Edge::start_market_tweaked(
            tag,
            &Self::tenants(),
            &net.base,
            MeshFixture::enabled(&kube.base),
            move |opts, dir| {
                if let Some(ledger) = ledger {
                    // The harness key is a test key: seed the test ledger.
                    std::fs::write(dir.join("market-test.json"), ledger.to_string())
                        .expect("seed market-test.json");
                }
                opts.engine_socket = Some(dir.join("docker.sock"));
                let market = opts.market.as_mut().expect("the market is on");
                market.vms = Some(losos_registrar::vms::VmOpts {
                    catalogue: None,
                    shape: losos_registrar::vms::Shape::default(),
                    edge_ports: (24000, 24999),
                    emulate: false,
                    upload_dir: dir.path_str("vm-images"),
                    max_upload_bytes: max_upload,
                    fetch_base: "https://register.example.test".to_string(),
                    domain: Some(Self::domain().to_string()),
                });
            },
        )
        .await;
        let engine = EngineStub::at(&edge.dir.join("docker.sock"), services);
        Self {
            net,
            kube,
            engine,
            edge,
        }
    }

    /// Buyer and seller on the market, the seller also cleared for the mesh
    /// so it can join and say it hosts machines.
    fn tenants() -> Vec<TenantSpec> {
        vec![
            TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN)
                .with_market()
                .with_cluster(),
            TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
        ]
    }

    /// The seller joins the mesh, hosting machines or not.
    pub(crate) async fn join(&self, host_vms: bool) {
        let ask = json!({
            "appliance_id": "seller-box",
            "token": GOOD_TOKEN,
            "node_name": "seller-box",
            "share_compute": false,
            "host_vms": host_vms,
            "node_id": EngineStub::sellers_node(),
        });
        let (status, body) = self.edge.post("/cluster/join", ask).await;
        assert_eq!(status, 200, "{body}");
    }

    /// The buyer's account, once the first order's machines are made.
    pub(crate) async fn made(&self) -> Value {
        for _ in 0..100 {
            let account = buyer_account(&self.edge).await;
            if account["purchases"][0]["vm"]["created"] == true {
                return account;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the machines were never created");
    }

    pub(crate) async fn end(self) {
        self.edge.shutdown().await;
        self.kube.shutdown().await;
        drop(self.net);
    }
}

/// What the runner of the service `spec` is told.
pub(crate) fn told(spec: &Value) -> Value {
    let env = &spec["TaskTemplate"]["ContainerSpec"]["Env"][0];
    let env = env.as_str().expect("an environment");
    parse(env.strip_prefix("LOSOS_MACHINE=").expect("the machine"))
}
