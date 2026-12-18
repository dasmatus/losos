//! Shared fixtures for the registrar's integration tests: a real `ServeOpts`,
//! router, socket and files. Only the *operator* is faked: the NixOS module
//! that writes `tenants.json` and the hand-placed `/var/secrets` token files.
//! Each test binary uses a slice of it and declares it `pub mod common`, so
//! the slice it leaves unused is not dead code.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::http::{Method, StatusCode, Uri};
use axum::response::IntoResponse;
use axum::Router;
pub use losos_registrar::gateway::GatewayOpts;
use losos_registrar::opts::ServeOpts;
use tokio::sync::oneshot;

pub mod chain;
pub mod coins;
pub mod escrow;
pub mod serve_opts;
pub mod start;

pub use start::Setup;

/// A 64-hex-character token, the shape the docs describe for a real appliance.
pub const GOOD_TOKEN: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0";
/// A second valid token, distinct from [`GOOD_TOKEN`].
pub const OTHER_TOKEN: &str = "abad1deaabad1deaabad1deaabad1deaabad1deaabad1deaabad1deaabad1dea";
/// The shape of a real rke2 node token: `K10<ca hash>::server:<password>`.
/// Long, and carrying `:` — which `token_fault` allows and a control-character
/// check must not be tightened into rejecting.
pub const MESH_AGENT_TOKEN: &str =
    "K10bb0dcafebb0dcafebb0dcafebb0dcafebb0dcafebb0dcafe::server:meshpassword0123456789";
/// The `ServiceAccount` bearer token the registrar presents to the apiserver.
pub const KUBE_TOKEN: &str = "eyJhbGciOiJSUzI1NiIsImtpZCI6Imxvc29zLXJlZ2lzdHJhciJ9.stub";

/// A directory under the system temp dir, removed when the guard drops.
///
/// Uniquified by pid, the wall clock and a per-process counter, so neither
/// `cargo test`'s parallel threads nor two concurrent `cargo test` runs ever
/// share one.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// # Panics
    /// When the fixture cannot be set up; a test should fail there.
    pub fn new(_tag: &str) -> Self {
        // The clock alone can repeat across threads (a coarse clock, or two
        // calls inside one tick); the counter cannot within one process.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("l-{}-{nanos}-{n}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }

    #[must_use]
    pub fn path_str(&self, name: &str) -> String {
        self.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// One row of the operator whitelist: an appliance id, the hostname it may
/// claim, the contents of its token file (`None` writes no file at all — the
/// "operator forgot to place the secret" case), and whether the operator has
/// cleared it for the mesh cluster.
pub struct TenantSpec {
    pub id: &'static str,
    pub hostname: String,
    pub token: Option<String>,
    pub cluster: bool,
    pub market: bool,
    /// `losos.edge.tenants.<id>.relayZone` — this tenant is a spoke.
    pub relay_zone: Option<String>,
}

impl TenantSpec {
    #[must_use]
    pub fn new(id: &'static str, hostname: &str, token: &str) -> Self {
        Self {
            id,
            hostname: hostname.to_string(),
            token: Some(token.to_string()),
            cluster: false,
            market: false,
            relay_zone: None,
        }
    }

    /// `losos.edge.tenants.<id>.relayZone = zone` — may relay boxes under it.
    #[must_use]
    pub fn with_relay_zone(mut self, zone: &str) -> Self {
        self.relay_zone = Some(zone.to_string());
        self
    }

    /// A tenant whose token file is never created.
    #[must_use]
    pub fn without_token_file(id: &'static str, hostname: &str) -> Self {
        Self {
            id,
            hostname: hostname.to_string(),
            token: None,
            cluster: false,
            market: false,
            relay_zone: None,
        }
    }

    /// `losos.edge.tenants.<id>.market = true` — may buy and sell.
    #[must_use]
    pub fn with_market(mut self) -> Self {
        self.market = true;
        self
    }

    /// `losos.edge.tenants.<id>.cluster = true` — cleared for mesh enrolment.
    #[must_use]
    pub fn with_cluster(mut self) -> Self {
        self.cluster = true;
        self
    }
}

/// The `serve` flags that turn the mesh half on.
///
/// Every test that predates the mesh starts an [`Edge`] with
/// [`MeshFixture::default`], i.e. none of these flags — which is exactly the
/// argument list `modules/edge.nix` generates for
/// `losos.edge.cluster.enable = false`. Those tests therefore keep asserting
/// that the master-proxy half is untouched by the join route existing.
#[derive(Default)]
pub struct MeshFixture {
    /// Written to `mesh-agent.token`; enables `/cluster/join`.
    pub agent_token: Option<String>,
    /// `--mesh-server-addr`, the `https://<addr>:9345` an agent registers on.
    pub server_addr: Option<String>,
    /// `--kube-api`. A plain-HTTP stub in these tests: the registrar only
    /// demands a pinned CA for an https apiserver.
    pub kube_api: Option<String>,
    /// Written to `kube.token`; `--kube-token-file`.
    pub kube_token: Option<String>,
}

impl MeshFixture {
    /// A fully configured mesh edge pointed at `kube_api`.
    #[must_use]
    pub fn enabled(kube_api: &str) -> Self {
        Self {
            agent_token: Some(MESH_AGENT_TOKEN.to_string()),
            server_addr: Some("https://198.51.100.7:9345".to_string()),
            kube_api: Some(kube_api.to_string()),
            kube_token: Some(KUBE_TOKEN.to_string()),
        }
    }
}

/// What the test edge sells, for the hardware routes.
pub const HARDWARE_CATALOGUE: &str = r#"{"currency":"usd","countries":["SK","DE"],"items":[
    {"sku":"box","name":"LosOS box","detail":"x86_64 mini PC, 16 GB, 1 TB","unit_amount":44900},
    {"sku":"gateway","name":"LosOS edge gateway","detail":"x86_64 mini PC, 16 GB, 1 TB","unit_amount":39900}]}"#;
/// The zone and address the domains fixture serves.
pub const DNS_ZONE: &str = "boxes.example.test";
pub const EDGE_IPV4: &str = "203.0.113.7";

/// USDC on Base Sepolia through the chain stand-in whose URL is in
/// `usdc-rpc-url`, held in its escrow and released by the edge's key.
///
/// # Panics
/// When the fixture cannot be set up; a test should fail there.
#[must_use]
pub fn usdc_opts(dir: &TempDir) -> losos_registrar::stablecoin::UsdcOpts {
    use losos_registrar::coins::PriceSource;
    use losos_registrar::stablecoin::{network, UsdcChain, UsdcOpts};
    let silent = "http://127.0.0.1:9".to_string();
    UsdcOpts {
        chains: vec![UsdcChain {
            network: network("base-sepolia").expect("base-sepolia"),
            rpc_file: dir.path_str("usdc-rpc-url"),
            pay: Some(chain::PAY.to_string()),
            treasury: chain::TREASURY.to_string(),
            genesis: None,
        }],
        ens_rpc_file: None,
        // Prices that never answer: no test here needs an ETH or SOL price.
        price_sources: [
            PriceSource::Kraken {
                base: silent.clone(),
            },
            PriceSource::CoinGecko { base: silent },
        ],
        releaser_file: Some(dir.path_str("usdc-releaser-key")),
    }
}

/// A last-minute change to the options, for flags with no fixture of their own.
pub type Tweak = Box<dyn FnOnce(&mut ServeOpts, &TempDir) + Send>;

/// A running registrar: its temp state directory, its base URL, and the
/// handles needed to stop it.
pub struct Edge {
    pub dir: TempDir,
    pub base: String,
    /// The provider listener Traefik would poll.
    pub provider_base: String,
    discovery: losos_registrar::server::Discovery,
    pub client: reqwest::Client,
    stop: Option<oneshot::Sender<()>>,
    join: Option<tokio::task::JoinHandle<miette::Result<()>>>,
}

impl Edge {
    /// Write the whitelist + token files, then start `serve` on an ephemeral
    /// port. `reconcile_interval` is deliberately short so a test can observe
    /// a steady-state pass without waiting on production's 15s tick.
    pub async fn start(tag: &str, tenants: &[TenantSpec]) -> Self {
        Self::start_with_mesh(tag, tenants, MeshFixture::default()).await
    }

    /// As [`Edge::start`], with the mesh half configured.
    pub async fn start_with_mesh(tag: &str, tenants: &[TenantSpec], mesh: MeshFixture) -> Self {
        Self::start_general(Setup {
            mesh,
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// As [`Edge::start`], with the market's USDC network on `chain_rpc` and
    /// `seller-box` already enrolled in the mesh with compute sharing on —
    /// the market only sells what an appliance is sharing.
    pub async fn start_with_market(tag: &str, tenants: &[TenantSpec], chain_rpc: &str) -> Self {
        Self::start_market(
            tag,
            tenants,
            chain_rpc,
            MeshFixture::default(),
            &[("seller-box", true)],
        )
        .await
    }

    /// As [`Edge::start_with_market`], with the mesh half configured too, so
    /// a paid storage order has an apiserver to be fulfilled against.
    pub async fn start_with_market_and_mesh(
        tag: &str,
        tenants: &[TenantSpec],
        chain_rpc: &str,
        mesh: MeshFixture,
    ) -> Self {
        Self::start_market(tag, tenants, chain_rpc, mesh, &[("seller-box", true)]).await
    }

    /// The general form: `enrolled` lists `(appliance id, share_compute)` for
    /// every appliance that has already joined the mesh, written into
    /// `registry.json` before the edge starts.
    pub async fn start_market(
        tag: &str,
        tenants: &[TenantSpec],
        chain_rpc: &str,
        mesh: MeshFixture,
        enrolled: &[(&str, bool)],
    ) -> Self {
        Self::start_general(Setup {
            mesh,
            chain_rpc: Some(chain_rpc.to_string()),
            enrolled,
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// As [`Edge::start_market`], with the test ledger (`market-test.json`,
    /// the ledger of Base Sepolia's mode) written before the edge
    /// starts, for states a test cannot reach in real time (an entitlement
    /// that lapsed a month ago).
    pub async fn start_market_with_state(
        tag: &str,
        tenants: &[TenantSpec],
        chain_rpc: &str,
        mesh: MeshFixture,
        enrolled: &[(&str, bool)],
        market_state: &serde_json::Value,
    ) -> Self {
        Self::start_general(Setup {
            mesh,
            chain_rpc: Some(chain_rpc.to_string()),
            enrolled,
            market_state: Some(market_state),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// Every market knob at once: who is enrolled, an optional seeded test
    /// ledger, and a last change to the options (how the USDC tests add
    /// networks and the coin tests their coins).
    pub async fn start_market_full(
        tag: &str,
        tenants: &[TenantSpec],
        chain_rpc: &str,
        enrolled: &[(&str, bool)],
        market_state: Option<&serde_json::Value>,
        tweak: impl FnOnce(&mut ServeOpts, &TempDir) + Send + 'static,
    ) -> Self {
        Self::start_general(Setup {
            chain_rpc: Some(chain_rpc.to_string()),
            enrolled,
            market_state,
            tweak: Some(Box::new(tweak)),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// As [`Edge::start_market_and_mesh_tweaked`], with the test ledger
    /// written before the edge starts: for a lapsed entitlement whose door
    /// the edge should have shut.
    pub async fn start_market_state_tweaked(
        tag: &str,
        tenants: &[TenantSpec],
        chain_rpc: &str,
        mesh: MeshFixture,
        enrolled: &[(&str, bool)],
        market_state: &serde_json::Value,
        tweak: impl FnOnce(&mut ServeOpts, &TempDir) + Send + 'static,
    ) -> Self {
        Self::start_general(Setup {
            mesh,
            chain_rpc: Some(chain_rpc.to_string()),
            enrolled,
            market_state: Some(market_state),
            tweak: Some(Box::new(tweak)),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// As [`Edge::start_market`], with a last change to the options: how the
    /// machine tests turn on `--vm-*`, which has no fixture of its own.
    pub async fn start_market_tweaked(
        tag: &str,
        tenants: &[TenantSpec],
        chain_rpc: &str,
        mesh: MeshFixture,
        tweak: impl FnOnce(&mut ServeOpts, &TempDir) + Send + 'static,
    ) -> Self {
        Self::start_general(Setup {
            mesh,
            chain_rpc: Some(chain_rpc.to_string()),
            tweak: Some(Box::new(tweak)),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// As [`Edge::start_with_market_and_mesh`], with a last change to the
    /// options: how the backup door's tests name its image.
    pub async fn start_market_and_mesh_tweaked(
        tag: &str,
        tenants: &[TenantSpec],
        chain_rpc: &str,
        mesh: MeshFixture,
        tweak: impl FnOnce(&mut ServeOpts, &TempDir) + Send + 'static,
    ) -> Self {
        Self::start_general(Setup {
            mesh,
            chain_rpc: Some(chain_rpc.to_string()),
            enrolled: &[("seller-box", true)],
            tweak: Some(Box::new(tweak)),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// As [`Edge::start`], serving `pin` at `/tunnel-pin`.
    pub async fn start_with_tunnel_pin(tag: &str, tenants: &[TenantSpec], pin: &str) -> Self {
        Self::start_general(Setup {
            tunnel_pin: Some(pin),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// An edge (a claimed gateway when `gateway` is given) with a
    /// market store seeded from `market_state` and the domains half on,
    /// looking records up at `doh_url`. The market's chain points nowhere:
    /// domains read the store and never ask the chain.
    pub async fn start_with_domains(
        tag: &str,
        tenants: &[TenantSpec],
        market_state: &serde_json::Value,
        gateway: Option<GatewayOpts>,
        doh_url: &str,
    ) -> Self {
        Self::start_general(Setup {
            chain_rpc: Some("http://127.0.0.1:9".to_string()),
            market_state: Some(market_state),
            gateway,
            doh_url: Some(doh_url),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// An official hub for the relayed-domain tests: as
    /// [`Edge::start_with_domains`], with `enrolled` boxes already in the
    /// mesh and `tweak` applied last (how a test turns `--relay-routes` on).
    pub async fn start_official_hub(
        tag: &str,
        tenants: &[TenantSpec],
        market_state: &serde_json::Value,
        gateway: GatewayOpts,
        doh_url: &str,
        enrolled: &[(&str, bool)],
        tweak: impl FnOnce(&mut ServeOpts, &TempDir) + Send + 'static,
    ) -> Self {
        Self::start_general(Setup {
            chain_rpc: Some("http://127.0.0.1:9".to_string()),
            enrolled,
            market_state: Some(market_state),
            gateway: Some(gateway),
            doh_url: Some(doh_url),
            tweak: Some(Box::new(tweak)),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// As [`Edge::start`], with `tweak` applied to the options just before
    /// `serve` starts: how the federation tests turn on the uplink and open
    /// enrolment, whose flags have no fixture of their own.
    pub async fn start_custom(
        tag: &str,
        tenants: &[TenantSpec],
        tweak: impl FnOnce(&mut ServeOpts, &TempDir) + Send + 'static,
    ) -> Self {
        Self::start_general(Setup {
            tweak: Some(Box::new(tweak)),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// As [`Edge::start_custom`], on a listener the caller bound first, so
    /// the options can name the edge's own URL (a gateway's
    /// `--secondary-self-url`).
    pub async fn start_custom_on(
        tag: &str,
        tenants: &[TenantSpec],
        listener: tokio::net::TcpListener,
        tweak: impl FnOnce(&mut ServeOpts, &TempDir) + Send + 'static,
    ) -> Self {
        Self::start_general(Setup {
            listener: Some(listener),
            tweak: Some(Box::new(tweak)),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// As [`Edge::start_with_market`] with no one enrolled, and a
    /// last-minute change to the options.
    pub async fn start_market_custom(
        tag: &str,
        tenants: &[TenantSpec],
        chain_rpc: &str,
        tweak: impl FnOnce(&mut ServeOpts, &TempDir) + Send + 'static,
    ) -> Self {
        Self::start_general(Setup {
            chain_rpc: Some(chain_rpc.to_string()),
            tweak: Some(Box::new(tweak)),
            ..Setup::new(tag, tenants)
        })
        .await
    }

    /// Poll `/health` until the server accepts, or give up after 5s.
    async fn wait_until_ready(&self) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            let responded = self
                .client
                .get(format!("{}/health", self.base))
                .send()
                .await
                .is_ok_and(|r| r.status().is_success());
            if responded {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("the registrar never became ready");
    }

    #[must_use]
    pub fn token_path(&self, id: &str) -> PathBuf {
        self.dir.join(&format!("{id}.token"))
    }

    #[must_use]
    pub fn tenants_path(&self) -> PathBuf {
        self.dir.join("tenants.json")
    }

    /// What Traefik's HTTP provider would read now, or `None` while it routes
    /// nothing (the document `{}`). JSON, which `serde_yaml` reads too.
    #[must_use]
    pub fn traefik_yaml(&self) -> Option<String> {
        self.discovery.document().filter(|d| d != "{}")
    }

    #[must_use]
    pub fn tunnel_json(&self) -> Option<String> {
        std::fs::read_to_string(self.dir.join("tunnel.json")).ok()
    }

    #[must_use]
    pub fn registry_json(&self) -> Option<String> {
        std::fs::read_to_string(self.dir.join("registry.json")).ok()
    }

    /// The file `losos-mesh-taint.service` reads on the real edge.
    #[must_use]
    pub fn compute_windows(&self) -> Option<serde_json::Value> {
        let text = std::fs::read_to_string(self.dir.join("compute-windows.json")).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// Rewrite the whitelist while the registrar is running, the way an
    /// operator switch would.
    pub fn rewrite_tenants(&self, tenants: &[TenantSpec]) {
        write_tenants(&self.dir, tenants);
    }

    /// `POST <base><path>` with a JSON body. Returns the status and body.
    ///
    /// # Panics
    /// When the fixture cannot be set up; a test should fail there.
    pub async fn post(&self, path: &str, body: serde_json::Value) -> (u16, String) {
        let response = self
            .client
            .post(format!("{}{path}", self.base))
            .json(&body)
            .send()
            .await
            .expect("request reaches the registrar");
        let status = response.status().as_u16();
        let text = response.text().await.unwrap_or_default();
        (status, text)
    }

    pub async fn register(&self, id: &str, hostname: &str, token: &str) -> (u16, String) {
        self.post(
            "/register",
            serde_json::json!({ "appliance_id": id, "token": token, "hostname": hostname }),
        )
        .await
    }

    pub async fn heartbeat(&self, id: &str, token: &str) -> (u16, String) {
        self.post(
            "/heartbeat",
            serde_json::json!({ "appliance_id": id, "token": token }),
        )
        .await
    }

    /// A `/cluster/join` with the default 23:00-07:00 window.
    pub async fn join(&self, id: &str, node_name: &str, token: &str) -> (u16, String) {
        self.post(
            "/cluster/join",
            serde_json::json!({
                "appliance_id": id,
                "token": token,
                "node_name": node_name,
                "share_compute": true,
                "window_start": "23:00",
                "window_end": "07:00",
            }),
        )
        .await
    }

    /// Poll `check` until it holds or the deadline passes. Returns whether it
    /// held, so the caller can assert with a message carrying the final state.
    /// As [`Edge::wait_for`], for a check that has to ask over HTTP.
    pub async fn wait_for_async<F, Fut>(&self, mut check: F) -> bool
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if check().await {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        check().await
    }

    pub async fn wait_for<F: FnMut() -> bool>(&self, mut check: F) -> bool {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if check() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        check()
    }

    /// Stop the server and wait for `serve` to return, so a panic inside it
    /// fails the test instead of vanishing with the runtime.
    ///
    /// # Panics
    /// When the fixture cannot be set up; a test should fail there.
    pub async fn shutdown(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(join) = self.join.take() {
            let outcome = tokio::time::timeout(Duration::from_secs(5), join).await;
            match outcome {
                Ok(Ok(Ok(()))) => {}
                Ok(Ok(Err(e))) => panic!("serve returned an error: {e:?}"),
                Ok(Err(e)) => panic!("serve task panicked: {e}"),
                Err(e) => panic!("serve did not stop within 5s of the shutdown signal: {e}"),
            }
        }
    }
}

/// Write `tenants.json` plus one token file per tenant that has token content.
fn write_tenants(dir: &TempDir, tenants: &[TenantSpec]) {
    let mut map: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    for spec in tenants {
        let token_path = dir.join(&format!("{}.token", spec.id));
        match &spec.token {
            Some(token) => std::fs::write(&token_path, token).expect("write token file"),
            None => {
                let _ = std::fs::remove_file(&token_path);
            }
        }
        map.insert(
            spec.id.to_string(),
            serde_json::json!({
                "hostname": spec.hostname,
                "token_file": token_path.to_string_lossy(),
                "cluster": spec.cluster,
                "market": spec.market,
                "relay_zone": spec.relay_zone,
            }),
        );
    }
    let json = serde_json::to_vec_pretty(&map).expect("serialize tenants.json");
    std::fs::write(dir.join("tenants.json"), json).expect("write tenants.json");
}

/// The cluster IP [`KubeStub`] gives every Service.
pub const STUB_CLUSTER_IP: &str = "10.43.7.9";

/// A stand-in for the mesh apiserver.
///
/// It exists because the property under test is *what the join handler does
/// before it hands out a token*: it must delete the caller's `Node` object and
/// its node-password `Secret`, and it must refuse the join outright if that
/// fails. Asserting that against a real rke2 cluster belongs in the VM tests;
/// asserting it here needs something that records the requests and can be told
/// to fail on demand.
///
/// Plain HTTP on loopback, which the registrar accepts for a non-`https`
/// `--kube-api` (see `cleanup_stale_node`). Nothing secret crosses it.
pub struct KubeStub {
    pub base: String,
    state: StubState,
    stop: Option<oneshot::Sender<()>>,
    join: Option<tokio::task::JoinHandle<()>>,
}

#[derive(Clone)]
struct StubState {
    /// The `METHOD path` of every request the stub saw, in order.
    seen: Arc<Mutex<Vec<String>>>,
    /// The JSON body of every request that had one, with its `METHOD path`.
    bodies: Arc<Mutex<Vec<(String, serde_json::Value)>>>,
    /// What to answer with. 404 is the apiserver's "no such node", which the
    /// handler must treat as a clean result.
    status: StatusCode,
    /// The bearer token every request is expected to carry.
    expect_bearer: Option<String>,
    /// The `status.phase` a `GET` of a `PersistentVolumeClaim` reports.
    claim_phase: Arc<Mutex<String>>,
    /// Nodes that are not `Ready` (`false`) or not in the mesh at all
    /// (`true`, answered 404). Every other node is `Ready`.
    nodes_down: Arc<Mutex<BTreeMap<String, bool>>>,
    /// The cluster IP every Service reports, so a test can point the backup
    /// door's probe at an address it controls.
    cluster_ip: Arc<Mutex<String>>,
}

impl KubeStub {
    /// A stub that answers every request with `status`.
    pub async fn start(status: u16) -> Self {
        Self::start_inner(status, None, "Bound").await
    }

    /// A stub whose claims report `phase` until told otherwise.
    pub async fn start_with_claim_phase(status: u16, phase: &str) -> Self {
        Self::start_inner(status, None, phase).await
    }

    /// A stub that also asserts the `Authorization` header, so a join that
    /// forgot the `ServiceAccount` token fails loudly instead of passing because
    /// the stub did not care.
    pub async fn expecting_bearer(status: u16, token: &str) -> Self {
        Self::start_inner(status, Some(token.to_string()), "Bound").await
    }

    async fn start_inner(status: u16, expect_bearer: Option<String>, phase: &str) -> Self {
        let state = StubState {
            seen: Arc::new(Mutex::new(Vec::new())),
            bodies: Arc::new(Mutex::new(Vec::new())),
            status: StatusCode::from_u16(status).expect("a valid status code"),
            expect_bearer,
            claim_phase: Arc::new(Mutex::new(phase.to_string())),
            nodes_down: Arc::new(Mutex::new(BTreeMap::new())),
            cluster_ip: Arc::new(Mutex::new(STUB_CLUSTER_IP.to_string())),
        };
        let app = Router::new()
            .fallback(stub_handler)
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the kube stub");
        let port = listener.local_addr().expect("local_addr").port();
        let (stop, rx) = oneshot::channel::<()>();
        let join = tokio::spawn(async move {
            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    let _ = rx.await;
                })
                .await;
        });
        Self {
            base: format!("http://127.0.0.1:{port}"),
            state,
            stop: Some(stop),
            join: Some(join),
        }
    }

    /// Every request the stub saw, as `METHOD path`.
    ///
    /// # Panics
    /// When the fixture cannot be set up; a test should fail there.
    #[must_use]
    pub fn seen(&self) -> Vec<String> {
        self.state
            .seen
            .lock()
            .expect("the stub's request log is not poisoned")
            .clone()
    }

    /// The JSON body of every request that carried one, as
    /// `(METHOD path, body)`.
    ///
    /// # Panics
    /// When the fixture cannot be set up; a test should fail there.
    #[must_use]
    pub fn bodies(&self) -> Vec<(String, serde_json::Value)> {
        self.state
            .bodies
            .lock()
            .expect("the stub's body log is not poisoned")
            .clone()
    }

    /// What a `GET` of any claim reports from now on (`Bound` by default).
    ///
    /// # Panics
    /// When the fixture cannot be set up; a test should fail there.
    pub fn set_claim_phase(&self, phase: &str) {
        *self
            .state
            .claim_phase
            .lock()
            .expect("the stub's claim phase is not poisoned") = phase.to_string();
    }

    /// Take node `name` out of `Ready` (`gone`: out of the mesh entirely), or
    /// with `up` put it back.
    ///
    /// # Panics
    /// When the fixture cannot be set up; a test should fail there.
    pub fn set_node(&self, name: &str, up: bool, gone: bool) {
        let mut down = self
            .state
            .nodes_down
            .lock()
            .expect("the stub's nodes are not poisoned");
        if up {
            down.remove(name);
        } else {
            down.insert(name.to_string(), gone);
        }
    }

    /// The cluster IP every Service reports from now on. Pointing it at a
    /// loopback address lets a test stand in for a volume's server.
    ///
    /// # Panics
    /// When the fixture cannot be set up; a test should fail there.
    pub fn set_cluster_ip(&self, ip: &str) {
        *self
            .state
            .cluster_ip
            .lock()
            .expect("the stub's cluster ip is not poisoned") = ip.to_string();
    }

    pub async fn shutdown(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(join) = self.join.take() {
            let _ = tokio::time::timeout(Duration::from_secs(5), join).await;
        }
    }
}

async fn stub_handler(
    axum::extract::State(state): axum::extract::State<StubState>,
    headers: axum::http::HeaderMap,
    method: Method,
    uri: Uri,
    body: axum::body::Bytes,
) -> axum::response::Response {
    state
        .seen
        .lock()
        .expect("the stub's request log is not poisoned")
        .push(format!("{method} {}", uri.path()));
    if let Ok(json) = serde_json::from_slice(&body) {
        state
            .bodies
            .lock()
            .expect("the stub's body log is not poisoned")
            .push((format!("{method} {}", uri.path()), json));
    }
    if let Some(expected) = &state.expect_bearer {
        let supplied = headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        if supplied != format!("Bearer {expected}") {
            return StatusCode::UNAUTHORIZED.into_response();
        }
    }
    // A machine order's Service, for the address Traefik is pointed at.
    if method == Method::GET && uri.path().contains("/services/") {
        return axum::Json(serde_json::json!({
            "spec": { "clusterIP": state.cluster_ip.lock().expect("the stub's cluster ip is not poisoned").clone() }
        }))
        .into_response();
    }
    // A backup server whose pod reports `Ready`, which is what the market's
    // health probe waits for before it asks the volume itself.
    if method == Method::GET && uri.path().contains("/deployments/") {
        return axum::Json(serde_json::json!({ "status": { "readyReplicas": 1 } })).into_response();
    }
    // Every replica the stub was asked to create, running.
    if method == Method::GET && uri.path().ends_with("/virtualmachines") {
        let items: Vec<serde_json::Value> = state
            .bodies
            .lock()
            .expect("the stub's body log is not poisoned")
            .iter()
            .filter(|(k, _)| k.starts_with("POST ") && k.ends_with("/virtualmachines"))
            .map(|(_, vm)| {
                serde_json::json!({
                    "metadata": vm["metadata"],
                    "status": { "printableStatus": "Running" },
                })
            })
            .collect();
        return axum::Json(serde_json::json!({ "items": items })).into_response();
    }
    if let Some(name) = uri
        .path()
        .strip_prefix("/api/v1/nodes/")
        .filter(|_| method == Method::GET)
    {
        let down = state
            .nodes_down
            .lock()
            .expect("the stub's nodes are not poisoned")
            .get(name)
            .copied();
        return match down {
            Some(true) => StatusCode::NOT_FOUND.into_response(),
            ready => axum::Json(serde_json::json!({
                "metadata": { "name": name },
                "status": { "conditions": [
                    { "type": "MemoryPressure", "status": "False" },
                    { "type": "Ready", "status": if ready.is_none() { "True" } else { "False" } },
                ]},
            }))
            .into_response(),
        };
    }
    if method == Method::GET && uri.path().contains("/persistentvolumeclaims/") {
        let phase = state
            .claim_phase
            .lock()
            .expect("the stub's claim phase is not poisoned")
            .clone();
        // "Gone" stands for a claim an operator has deleted.
        if phase == "Gone" {
            return StatusCode::NOT_FOUND.into_response();
        }
        return axum::Json(serde_json::json!({ "status": { "phase": phase } })).into_response();
    }
    state.status.into_response()
}

/// An open gateway its owner has claimed, as far as the edge can tell: an
/// edge key made on start and settings measured at boot. Guest links and
/// domains need no more; the passport and the TPM quote are the boxes'
/// check (`losos_access::gateway::check`).
///
/// # Panics
/// When the fixture cannot be set up; a test should fail there.
#[must_use]
pub fn claimed_gateway(dir: &Path) -> GatewayOpts {
    std::fs::create_dir_all(dir).expect("create gateway dir");
    let measured = dir.join("measured-settings.json");
    std::fs::write(&measured, "{\"version\":1}").expect("write measured settings");
    GatewayOpts {
        key_file: dir.join("edge.key").to_string_lossy().into_owned(),
        settings_file: dir.join("settings.json").to_string_lossy().into_owned(),
        measured_file: measured.to_string_lossy().into_owned(),
        tpm_dir: dir.join("tpm").to_string_lossy().into_owned(),
        tcti: "device:/dev/null".to_string(),
        front_addr: None,
    }
}
