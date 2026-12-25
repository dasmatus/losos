//! An edge that runs jobs, with a paid order and a stand-in Docker.

use std::time::Duration;

use serde_json::{json, Value};

use crate::common::chain::start_chain;
use crate::common::{Edge, MeshFixture, TenantSpec};
use crate::docker::Docker;

/// An edge with one paid compute order of 10 vCPU-hours, buyer-box's on
/// seller-box, and a job's way through it.
#[derive(losos_fields::Fields)]
#[fields(get, edit(edge))]
pub(super) struct Rig {
    edge: Edge,
    docker: Docker,
}

impl Rig {
    pub(super) async fn start(tag: &str) -> Self {
        let docker = Docker::default();
        let served = docker.clone();
        let (_chain, rpc) = start_chain().await;
        let mut tenants = [
            TenantSpec::new(
                "seller-box",
                "seller.example.test",
                "seller-token-0123456789abcdef0123456789abcdef",
            ),
            TenantSpec::new(
                "buyer-box",
                "buyer.example.test",
                "buyer-token-0123456789abcdef0123456789abcdef",
            ),
        ];
        for tenant in &mut tenants {
            tenant.set_market(true);
        }
        let ledger = json!({
            "mode": "test",
            "orders": { "ord_a": {
                "id": "ord_a", "listing_id": "lst", "buyer": "buyer-box",
                "seller": "seller-box", "kind": "compute", "quantity": 10,
                "unit_price": 1, "amount": 10, "fee": 0, "currency": "usd",
                "status": "paid", "created_at": 1, "paid_at": 1
            } }
        });
        let edge = Edge::start_market_state_tweaked(
            tag,
            &tenants,
            &rpc,
            MeshFixture::default(),
            &[("seller-box", true)],
            &ledger,
            move |opts, dir| {
                let socket = dir.join("docker.sock");
                served.serve(&socket);
                let rules = json!({ "images": ["busybox@sha256:aa"], "memoryMibPerVcpu": 2048 });
                std::fs::write(dir.join("jobs.json"), rules.to_string()).expect("write the rules");
                opts.set_engine_socket(Some(socket));
                opts.set_jobs_file(Some(dir.join("jobs.json")));
            },
        )
        .await;
        Self { edge, docker }
    }

    pub(super) async fn call(&self, path: &str, more: Value) -> (u16, Value) {
        let mut body = json!({ "appliance_id": "buyer-box", "token": "buyer-token-0123456789abcdef0123456789abcdef" });
        let fields = body.as_object_mut().expect("an object");
        fields.extend(more.as_object().expect("an object").clone());
        let (status, text) = self.edge.post(path, body).await;
        let answer = serde_json::from_str(&text).unwrap_or(Value::String(text));
        (status, answer)
    }

    /// Rent a two-vCPU job of up to two hours: four vCPU-hours.
    pub(super) async fn rent(&self, more: Value) -> (u16, Value) {
        let mut ask = json!({
            "image": "busybox@sha256:aa", "vcpu": 2, "memoryMib": 512,
            "maxSeconds": 7200, "command": ["echo", "hello"], "paid": true
        });
        let fields = ask.as_object_mut().expect("an object");
        fields.extend(more.as_object().expect("an object").clone());
        self.call("/market/compute/rent", ask).await
    }

    /// The one job, once it is in `state`.
    pub(super) async fn wait_for(&self, state: &str) -> Value {
        for _ in 0..200 {
            let (_, jobs) = self.call("/market/compute/jobs", json!({})).await;
            if jobs["jobs"][0]["state"] == state {
                return jobs["jobs"][0].clone();
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("the job never became {state}");
    }

    /// A file where the folder of kept output goes: nothing can be kept.
    pub(super) fn block_the_shelf(&self) {
        std::fs::write(self.edge.dir().join("job-logs"), "").expect("block the shelf");
    }

    pub(super) async fn wait_for_an_empty_swarm(&self) {
        for _ in 0..200 {
            if self.docker.specs().await.is_empty() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("services are left: {:?}", self.docker.specs().await);
    }
}
