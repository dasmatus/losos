//! How a test edge starts: the files `serve` reads, its options, and the
//! running server, from one [`Setup`].

use losos_registrar::opts::ServeOpts;
use tokio::sync::oneshot;

use super::serve_opts::{market_opts, seed, serve_opts};
use super::{write_tenants, Edge, GatewayOpts, MeshFixture, TempDir, TenantSpec, Tweak};

/// Everything an edge can start with; [`Setup::new`] is a plain edge.
#[derive(losos_fields::Fields)]
#[fields(with(
    mesh,
    tunnel_pin,
    chain_rpc,
    enrolled,
    market_state,
    gateway,
    listener,
    doh_url,
    tweak
))]
pub struct Setup<'a> {
    tag: &'a str,
    tenants: &'a [TenantSpec],
    mesh: MeshFixture,
    tunnel_pin: Option<&'a str>,
    /// The market's USDC network; `None` runs no market.
    chain_rpc: Option<String>,
    /// `(appliance id, share_compute)` of every box already in the mesh.
    enrolled: &'a [(&'a str, bool)],
    /// The test ledger written before the edge starts.
    market_state: Option<&'a serde_json::Value>,
    gateway: Option<GatewayOpts>,
    listener: Option<tokio::net::TcpListener>,
    /// Turns the domains half on, looking records up here.
    doh_url: Option<&'a str>,
    tweak: Option<Tweak>,
}

impl<'a> Setup<'a> {
    #[must_use]
    pub fn new(tag: &'a str, tenants: &'a [TenantSpec]) -> Self {
        Self {
            tag,
            tenants,
            mesh: MeshFixture::default(),
            tunnel_pin: None,
            chain_rpc: None,
            enrolled: &[],
            market_state: None,
            gateway: None,
            listener: None,
            doh_url: None,
            tweak: None,
        }
    }
}

impl Edge {
    pub(super) async fn start_general(setup: Setup<'_>) -> Self {
        let dir = TempDir::new(setup.tag);
        seed(&dir, setup.enrolled, setup.market_state);
        write_tenants(&dir, setup.tenants);
        let mut opts = serve_opts(&dir, setup.mesh, setup.tunnel_pin, setup.doh_url);
        opts.set_gateway(setup.gateway);
        opts.set_market(market_opts(&dir, setup.chain_rpc));
        if let Some(tweak) = setup.tweak {
            tweak(&mut opts, &dir);
        }
        Self::launch(dir, opts, setup.listener).await
    }

    async fn launch(
        dir: TempDir,
        opts: ServeOpts,
        listener: Option<tokio::net::TcpListener>,
    ) -> Self {
        let listener = match listener {
            Some(l) => l,
            None => tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("bind ephemeral port"),
        };
        let port = listener.local_addr().expect("local_addr").port();
        let provider = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the provider listener");
        let provider_base = format!(
            "http://{}",
            provider.local_addr().expect("provider local_addr")
        );
        let (stop, rx) = oneshot::channel::<()>();
        let app = losos_registrar::server::build(opts)
            .await
            .expect("build the registrar");
        let discovery = app.discovery();
        let join = tokio::spawn(async move {
            losos_registrar::server::serve_app(app, listener, Some(provider), async move {
                let _ = rx.await;
            })
            .await
        });

        let edge = Self {
            dir,
            base: format!("http://127.0.0.1:{port}"),
            provider_base,
            discovery,
            client: reqwest::Client::new(),
            stop: Some(stop),
            join: Some(join),
        };
        // `serve` does its registry load and first reconcile pass *before* it
        // starts accepting, so a successful /health is proof both finished —
        // without it a test could read the config files before they exist and
        // fail for a reason that has nothing to do with what it asserts.
        edge.wait_until_ready().await;
        edge
    }
}
