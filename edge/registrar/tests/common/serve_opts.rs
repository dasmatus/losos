//! The files a test edge's `serve` reads and the options it starts with.

use std::time::Duration;

use losos_registrar::opts::ServeOpts;

use super::{chain, usdc_opts, MeshFixture, TempDir, DNS_ZONE, EDGE_IPV4, HARDWARE_CATALOGUE};

/// The test ledger and the mesh's enrolled boxes, before `serve` reads them.
pub(super) fn seed(
    dir: &TempDir,
    enrolled: &[(&str, bool)],
    market_state: Option<&serde_json::Value>,
) {
    if let Some(market_state) = market_state {
        // Base Sepolia is a test network, so the market keeps the test
        // ledger.
        std::fs::write(
            dir.join("market-test.json"),
            serde_json::to_vec(market_state).expect("serialize market state"),
        )
        .expect("seed market-test.json");
    }
    if !enrolled.is_empty() {
        let windows: serde_json::Map<String, serde_json::Value> = enrolled
            .iter()
            .map(|(id, share)| {
                (
                    (*id).to_string(),
                    serde_json::json!({
                        "share_compute": share,
                        "window_start": "23:00",
                        "window_end": "07:00",
                        "tz": "UTC",
                    }),
                )
            })
            .collect();
        std::fs::write(
            dir.join("registry.json"),
            serde_json::to_vec(&serde_json::json!({ "tenants": {}, "compute_windows": windows }))
                .expect("serialize registry"),
        )
        .expect("seed registry.json");
    }

    std::fs::create_dir_all(dir.join("traefik")).expect("create traefik dir");
}

/// The market on `chain_rpc`'s network, with its catalogue and keys.
pub(super) fn market_opts(
    dir: &TempDir,
    chain_rpc: Option<String>,
) -> Option<Box<losos_registrar::market::MarketOpts>> {
    chain_rpc.map(|chain_rpc| {
        std::fs::write(dir.join("hardware.json"), HARDWARE_CATALOGUE).expect("write catalogue");
        std::fs::write(dir.join("usdc-rpc-url"), chain_rpc).expect("write rpc url");
        std::fs::write(dir.join("usdc-releaser-key"), chain::RELEASER_KEY).expect("write key");
        Box::new(losos_registrar::market::MarketOpts {
            state_file: dir.path_str("market.json"),
            currency: "usd".to_string(),
            fee_bps: losos_registrar::market::DEFAULT_FEE_BPS,
            storage_class: losos_registrar::market::DEFAULT_STORAGE_CLASS.to_string(),
            storage_image: None,
            hardware_catalogue: Some(dir.path_str("hardware.json")),
            vms: None,
            usdc: usdc_opts(dir),
            btc: None,
            xmr: None,
            zec: None,
            coin_fee_limit: losos_registrar::market::DEFAULT_COIN_FEE_LIMIT,
            offline_refund_secs: losos_registrar::slots::DEFAULT_OFFLINE_SECS,
            direct_pay: true,
        })
    })
}

/// The options of a plain edge in `dir`, with the mesh half and the
/// domains half when asked for.
pub(super) fn serve_opts(
    dir: &TempDir,
    mesh: MeshFixture,
    tunnel_pin: Option<&str>,
    doh_url: Option<&str>,
) -> ServeOpts {
    let mesh_agent_token_file = mesh.agent_token.map(|token| {
        std::fs::write(dir.join("mesh-agent.token"), token).expect("write mesh agent token");
        dir.path_str("mesh-agent.token")
    });
    let kube_token_file = mesh.kube_token.map(|token| {
        std::fs::write(dir.join("kube.token"), token).expect("write kube token");
        dir.path_str("kube.token")
    });

    let tunnel_pin_file = tunnel_pin.map(|pin| {
        std::fs::write(dir.join("tunnel.pin"), format!("{pin}\n")).expect("write tunnel pin");
        dir.path_str("tunnel.pin")
    });

    ServeOpts {
        listen: "127.0.0.1:0".to_string(),
        registry_path: dir.path_str("registry.json"),
        traefik_provider_listen: "127.0.0.1:0".to_string(),
        tunnel_config: dir.path_str("tunnel.json"),
        port_range: (50000, 50100),
        tunnel_pin_file,
        gateway: None,
        tenants_file: dir.path_str("tenants.json"),
        reconcile_interval: Duration::from_millis(50),
        heartbeat_ttl: Duration::from_mins(5),
        mesh_agent_token_file,
        mesh_server_addr: mesh.server_addr,
        // The default is the production `https://127.0.0.1:6443`, which
        // would make every cleanup demand a pinned CA — so a test that
        // supplies no stub gets a URL that cannot connect, which is the
        // honest shape of "this edge has no cluster".
        engine_socket: None,
        jobs_file: None,
        kube_api: mesh
            .kube_api
            .unwrap_or_else(|| "https://127.0.0.1:6443".to_string()),
        kube_token_file,
        kube_ca_file: None,
        compute_windows_file: dir.path_str("compute-windows.json"),
        market: None,
        inference: None,
        github_api_url: losos_registrar::provision::GITHUB_API_URL.to_string(),
        domains: doh_url.map(|doh_url| {
            Box::new(losos_registrar::domains::DomainsOpts {
                state_file: dir.path_str("domains.json"),
                zone: DNS_ZONE.to_string(),
                zone_file: dir.path_str("dns/boxes.example.test.zone"),
                nameservers: vec![format!("ns1.{DNS_ZONE}")],
                hostmaster: format!("hostmaster.{DNS_ZONE}"),
                ipv4: vec![EDGE_IPV4.parse().expect("edge ipv4")],
                ipv6: Vec::new(),
                doh_url: doh_url.to_string(),
                public_domain: "example.test".to_string(),
            })
        }),
        enrol_dir: None,
        uplink: None,
        secondary: None,
        official_cluster: None,
        official_peers: Vec::new(),
        bans_file: None,
        routes: None,
        operator: None,
        manage: None,
        calls_relay: None,
        ci_dir: None,
        tang: None,
        hidden: None,
        exit: None,
        ech: None,
        onramp: None,
    }
}
