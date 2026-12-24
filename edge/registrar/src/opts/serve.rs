//! `serve`'s flags as [`ServeOpts`]. The optional parts are in
//! `serve_parts.rs` and `serve_links.rs`.

use miette::{miette, Result};

use super::{
    arg, parse_calls_relay, parse_domains, parse_dur, parse_market, parse_onramp, parse_range,
    parse_routes, req, ServeOpts, GITHUB_API_URL,
};

impl ServeOpts {
    /// The flags after `serve`, already merged with the measured settings.
    pub(super) fn parse(rest: &[String]) -> Result<Self> {
        let range = arg(rest, "--port-range").ok_or_else(|| miette!("missing --port-range"))?;
        let (lo, hi) = parse_range(range)?;
        let (market, inference) = (parse_market(rest)?, Self::inference(rest)?);
        if let Some(vms) = market.as_ref().and_then(|market| market.vms.as_ref()) {
            vms.apart_from("--port-range", Some((lo, hi)))?;
            let models = inference.as_ref().map(|models| models.port_range);
            vms.apart_from("--llm-port-range", models)?;
        }
        Ok(Self {
            listen: arg(rest, "--listen")
                .unwrap_or("127.0.0.1:8443")
                .to_string(),
            registry_path: req(rest, "--registry")?.to_string(),
            traefik_provider_listen: arg(rest, "--traefik-provider-listen")
                .unwrap_or("127.0.0.1:8090")
                .to_string(),
            tunnel_config: req(rest, "--tunnel-config")?.to_string(),
            port_range: (lo, hi),
            tunnel_pin_file: arg(rest, "--tunnel-pin-file").map(str::to_string),
            tenants_file: req(rest, "--tenants-file")?.to_string(),
            reconcile_interval: parse_dur(arg(rest, "--reconcile-interval").unwrap_or("15s"))?,
            heartbeat_ttl: parse_dur(arg(rest, "--heartbeat-ttl").unwrap_or("120s"))?,
            mesh_agent_token_file: arg(rest, "--mesh-agent-token-file").map(str::to_string),
            mesh_server_addr: arg(rest, "--mesh-server-addr").map(str::to_string),
            engine_socket: arg(rest, "--engine-socket").map(Into::into),
            jobs_file: arg(rest, "--jobs-file").map(Into::into),
            kube_api: arg(rest, "--kube-api")
                .unwrap_or("https://127.0.0.1:6443")
                .trim_end_matches('/')
                .to_string(),
            kube_token_file: arg(rest, "--kube-token-file").map(str::to_string),
            kube_ca_file: arg(rest, "--kube-ca-file").map(str::to_string),
            compute_windows_file: arg(rest, "--compute-windows-file")
                .unwrap_or("/var/lib/losos-registrar/compute-windows.json")
                .to_string(),
            market,
            onramp: parse_onramp(rest)?,
            inference,
            gateway: Self::gateway(rest),
            github_api_url: arg(rest, "--github-api-url")
                .unwrap_or(GITHUB_API_URL)
                .trim_end_matches('/')
                .to_string(),
            domains: parse_domains(rest)?,
            routes: parse_routes(rest)?,
            enrol_dir: arg(rest, "--enrol-dir").map(str::to_string),
            ci_dir: arg(rest, "--ci-dir").map(str::to_string),
            hidden: Self::hidden(rest)?,
            exit: Self::exit(rest)?,
            tang: Self::tang(rest),
            operator: Self::operator(rest),
            manage: Self::manage(rest),
            calls_relay: parse_calls_relay(rest)?,
            ech: Self::ech(rest)?,
            secondary: Self::secondary(rest)?,
            official_cluster: Self::official_cluster(rest)?,
            official_peers: Self::official_peers(rest)?,
            bans_file: arg(rest, "--bans-file").map(str::to_string),
            uplink: Self::uplink(rest)?,
        })
    }
}
