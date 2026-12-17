//! Pure config generation. `desired_config` takes the live tenant set and
//! returns the routes Traefik discovers and the exact bytes of the tunnel's
//! service file (`crate::tunnel::ServerFile`). No IO, no time, no randomness
//! — fully deterministic and unit-testable.
//!
//! Traefik finds the boxes through its HTTP provider: it polls the
//! registrar's loopback provider listener (`server::provider_router`) for
//! [`provider_document`], the JSON form of the [`Routes`] the last reconcile
//! pass decided on. Nothing is written to Traefik's directory any more; the
//! file provider there carries only the NixOS-owned `register*.yml`.
//! The tunnel's file is rebuilt on every reconcile; only a change is written.
//!
//! The Traefik dynamic config is modeled as typed serde structs ([`Routes`]
//! and friends) so its shape — routers and services nested under `http`, each
//! router's `tls` block, the load-balancer server list — is enforced at
//! compile time. Traefik decodes an empty section such as `routers: {}` as
//! an error ("routers cannot be a standalone element") and then keeps the
//! routes it had, so every map is skipped when empty and no routes at all is
//! the document `{}`, which Traefik takes as "drop every box".

use std::collections::{BTreeMap, BTreeSet};
use std::net::{Ipv4Addr, SocketAddr};

use serde::{Deserialize, Serialize};

use crate::action::Action;
use crate::tunnel::{ClientFile, ClientService, ServerFile, ServerService};

/// A live tenant, from the registry's point of view, reduced to what the
/// config needs. `last_seen` is deliberately absent here — it is a runtime
/// concern of `registry`, not of config generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantView {
    pub id: String,
    pub hostname: String,
    pub tunnel_port: u16,
    /// The per-appliance tunnel service token. Populated by the reconciler
    /// (not the registry) by reading the tenant's token file, so the on-disk
    /// token file stays the single source of truth and tokens auto-rotate.
    pub token: String,
    /// The edge port of the box's second tunnel service, `<id>:llm`, when the
    /// box lends memory to AI models (`crate::inference`). No tenant's own
    /// service can take that name: `modules/edge.nix` refuses a tenant id
    /// with a colon, a relayed box is `<spoke>.<label>` and an enrolled one a
    /// DNS label, and neither label may hold one. The service
    /// forwards to the box's llama.cpp RPC server; only the model head on this
    /// edge connects to it. Populated by the reconciler like `token`.
    pub llm_port: Option<u16>,
    /// The names this box ends TLS for itself (`crate::passthrough`), or
    /// `None` for a box that leaves TLS to the edge. `Some` with a name
    /// missing means the box asked for passthrough and has no certificate
    /// for that name yet. Populated by the reconciler from the box's last
    /// heartbeat, like `llm_port`.
    pub tls: Option<Vec<String>>,
    /// The tunnel port its passthrough names go to while a standby serves
    /// for it (`crate::failover`); `None` is its own.
    pub serve_port: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Files {
    /// The boxes' routes for Traefik's HTTP provider. Empty with no live
    /// tenants, which [`provider_document`] renders as `{}`.
    pub traefik: Routes,
    /// The tunnel's service file. Always written: no services is a valid file.
    pub tunnel_json: String,
}

// ──────────────────────────────────────────────────────────────────────────
// Traefik dynamic config — typed model.
//
// These mirror the subset of Traefik's dynamic config the registrar serves
// (https://doc.traefik.io/traefik/reference/dynamic-configuration/file/; the
// HTTP provider decodes the same document). `#[serde(rename_all =
// "camelCase")]` maps the snake_case Rust fields to the camelCase keys
// Traefik expects (entryPoints, certResolver, loadBalancer). `BTreeMap` gives
// deterministic key order, so the document only changes when a route does
// (Traefik hashes each response and ignores one it has seen).
// Only what the registrar serves is modeled: a field Traefik does not know
// is a compile error here, not a runtime "unknown field".

/// Root of the provider document: `{"http": {...}, "tcp": {...}}`, each
/// section only when it routes something, or `{}` with no routes.
#[derive(Debug, Serialize, Deserialize)]
struct TraefikConfig {
    #[serde(default, skip_serializing_if = "Routes::is_empty")]
    http: Routes,
    #[serde(default, skip_serializing_if = "TcpRoutes::is_empty")]
    tcp: TcpRoutes,
}

/// The `http:` section of a dynamic config: routers, the middlewares they
/// use and the services they forward to. One value per source (the boxes,
/// the machines), merged by [`provider_document`]; names never collide across
/// sources because each source names its own entries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Routes {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    routers: BTreeMap<String, TraefikRouter>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    middlewares: BTreeMap<String, TraefikMiddleware>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    services: BTreeMap<String, TraefikService>,
    /// The `tcp:` section beside this one: the boxes that end TLS
    /// themselves. Not part of the `http` document; [`provider_document`]
    /// puts it beside it.
    #[serde(skip)]
    tcp: TcpRoutes,
}

/// The `tcp:` section of a dynamic config: one router per name a box holds
/// a certificate for, `HostSNI(<name>)` on `websecure` with
/// `tls.passthrough`, so Traefik reads the name from the ClientHello and
/// hands the TLS bytes on unopened, and one service per box at the same
/// tunnel port its `http` service uses.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TcpRoutes {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    routers: BTreeMap<String, TcpRouter>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    services: BTreeMap<String, TcpService>,
}

impl TcpRoutes {
    fn is_empty(&self) -> bool {
        self.routers.is_empty() && self.services.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TcpRouter {
    rule: String,
    service: String,
    entry_points: Vec<String>,
    tls: TcpTls,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TcpTls {
    passthrough: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TcpService {
    load_balancer: TcpLoadBalancer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TcpLoadBalancer {
    servers: Vec<TcpServer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TcpServer {
    address: String,
}

impl Routes {
    /// No router, middleware or service.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.routers.is_empty()
            && self.middlewares.is_empty()
            && self.services.is_empty()
            && self.tcp.is_empty()
    }

    /// The names routed by passthrough: the box behind each holds its own
    /// certificate for it, and this edge holds none. Sorted.
    #[must_use]
    pub fn passthrough_hosts(&self) -> Vec<String> {
        let mut hosts: Vec<String> = self
            .tcp
            .routers
            .values()
            .filter_map(|r| host_sni(&r.rule))
            .collect();
        hosts.sort();
        hosts.dedup();
        hosts
    }

    /// The hostnames routed, sorted: what the boxes are reachable at.
    #[must_use]
    pub fn hosts(&self) -> Vec<String> {
        let mut hosts: Vec<String> = self
            .routers
            .values()
            .flat_map(|r| {
                r.tls
                    .iter()
                    .flat_map(|t| t.domains.iter().map(|d| d.main.clone()))
            })
            .chain(self.passthrough_hosts())
            .collect();
        hosts.sort();
        hosts.dedup();
        hosts
    }

    /// Each service's address: the name of the router named after it, else
    /// of the first router that sends to it. What the Statistics page labels
    /// a service's row with (`crate::stats`).
    #[must_use]
    pub fn hosts_by_service(&self) -> BTreeMap<String, String> {
        let mut hosts = BTreeMap::new();
        for (name, router) in &self.routers {
            let Some(host) = router
                .tls
                .as_ref()
                .and_then(|t| t.domains.first())
                .map(|d| d.main.clone())
            else {
                continue;
            };
            if *name == router.service {
                hosts.insert(router.service.clone(), host);
            } else {
                hosts.entry(router.service.clone()).or_insert(host);
            }
        }
        for (name, router) in &self.tcp.routers {
            let Some(host) = host_sni(&router.rule) else {
                continue;
            };
            if *name == router.service {
                hosts.insert(router.service.clone(), host);
            } else {
                hosts.entry(router.service.clone()).or_insert(host);
            }
        }
        hosts
    }

    /// This source alone as a provider document, or `None` when it routes
    /// nothing.
    #[must_use]
    pub fn document(&self) -> Option<String> {
        (!self.is_empty()).then(|| provider_document([self]))
    }

    fn extend(&mut self, other: &Routes) {
        self.routers
            .extend(other.routers.iter().map(|(k, v)| (k.clone(), v.clone())));
        self.middlewares.extend(
            other
                .middlewares
                .iter()
                .map(|(k, v)| (k.clone(), v.clone())),
        );
        self.services
            .extend(other.services.iter().map(|(k, v)| (k.clone(), v.clone())));
        self.tcp.routers.extend(
            other
                .tcp
                .routers
                .iter()
                .map(|(k, v)| (k.clone(), v.clone())),
        );
        self.tcp.services.extend(
            other
                .tcp
                .services
                .iter()
                .map(|(k, v)| (k.clone(), v.clone())),
        );
    }

    /// Put [`OFFLINE_MIDDLEWARE`] in front of every router: a box Traefik
    /// cannot reach (switched off, rebooting, its tunnel down) answers with
    /// the edge's own page instead of a bare 502. `url` is the provider
    /// listener, which serves that page at `/offline/<status>`.
    #[must_use]
    pub fn with_offline_page(&self, url: &str) -> Routes {
        if self.routers.is_empty() {
            return self.clone();
        }
        let mut out = self.clone();
        for r in out.routers.values_mut() {
            if r.entry_points.iter().any(|e| e == "websecure") {
                r.middlewares.push(OFFLINE_MIDDLEWARE.to_string());
            }
        }
        out.middlewares.insert(
            OFFLINE_MIDDLEWARE.to_string(),
            TraefikMiddleware {
                errors: TraefikErrors {
                    status: OFFLINE_STATUSES.iter().map(|s| (*s).to_string()).collect(),
                    service: OFFLINE_MIDDLEWARE.to_string(),
                    query: "/offline/{status}".to_string(),
                },
            },
        );
        out.services.insert(
            OFFLINE_MIDDLEWARE.to_string(),
            TraefikService {
                load_balancer: TraefikLoadBalancer {
                    servers: vec![TraefikServer {
                        url: url.to_string(),
                    }],
                },
            },
        );
        out
    }
}

/// The middleware (and the service behind it) that answers for an
/// unreachable box. Tenant services are named after the tenant id, and no id
/// can be this one: an enrolled or relayed id is made of DNS labels, which
/// hold no underscore, and `modules/edge.nix` refuses it as a tenant id.
pub const OFFLINE_MIDDLEWARE: &str = "losos_offline";

/// What Traefik answers when it cannot reach a box: 502 when the tunnel
/// refuses or drops the connection, 504 when the box does not answer in
/// time. 503 is left alone, because a box sends it on purpose while an app
/// is starting.
pub const OFFLINE_STATUSES: [&str; 2] = ["502", "504"];

/// The provider document Traefik's HTTP provider reads: every source merged.
/// `{}` when nothing is routed, which Traefik takes as "no routes" (an empty
/// `http` section would be refused, and the old routes kept).
#[must_use]
pub fn provider_document<'a>(parts: impl IntoIterator<Item = &'a Routes>) -> String {
    let mut http = Routes::default();
    for part in parts {
        http.extend(part);
    }
    let tcp = std::mem::take(&mut http.tcp);
    serde_json::to_string(&TraefikConfig { http, tcp })
        .expect("serializing TraefikConfig is infallible for String/Vec/BTreeMap fields")
}

/// A per-appliance router: match `Host(<hostname>)`, forward to the service of
/// the same id, terminate TLS with the on-demand Let's Encrypt resolver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TraefikRouter {
    rule: String,
    service: String,
    entry_points: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    middlewares: Vec<String>,
    /// `None` for a router on a plain entry point (a box's Tor and I2P
    /// names on `losos-hidden`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tls: Option<TraefikTls>,
}

/// Per-router TLS: the `le` cert resolver and the hostname to obtain a cert
/// for. The registrar is the gatekeeper of which hostnames ever get certs —
/// Traefik obtains lazily on first hit for a router that exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TraefikTls {
    /// `None` is Traefik's own default certificate: no public authority
    /// issues for a Tor or I2P name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cert_resolver: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    domains: Vec<TraefikDomain>,
}

/// A `domains:` entry — `main` is the cert's primary SAN.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TraefikDomain {
    main: String,
}

/// The one middleware kind the registrar uses: `errors`, which hands a
/// response with one of `status` to `service` at `query` instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TraefikMiddleware {
    errors: TraefikErrors,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TraefikErrors {
    status: Vec<String>,
    service: String,
    query: String,
}

/// A per-appliance service: a load balancer with one server — the tunnel's
/// edge port for this appliance (`http://127.0.0.1:<tunnel_port>`), which
/// the tunnel (`crate::tunnel`) carries to the appliance's Nginx.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TraefikService {
    load_balancer: TraefikLoadBalancer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TraefikLoadBalancer {
    servers: Vec<TraefikServer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TraefikServer {
    url: String,
}

/// Render the Traefik routes and the tunnel's service file for the given
/// live tenants.
///
/// Traefik: one router + one service per tenant, `Host(<hostname>)` →
/// `http://127.0.0.1:<tunnel_port>`, with per-router `tls.certResolver: le`
/// and `tls.domains: [{main: <hostname>}]`. Traefik obtains the Let's Encrypt
/// cert lazily on the first hit for that router — so the *registrar* is the
/// gatekeeper of which hostnames ever get certs: it only writes routers for
/// authenticated tenants.
///
/// Tunnel: one service per tenant, bound on loopback (only Traefik, on the
/// same host, reaches it), with the per-appliance token the box presents.
#[must_use]
pub fn desired_config(tenants: &[TenantView]) -> Files {
    desired_config_with_hosts(tenants, &BTreeMap::new())
}

/// [`desired_config`], plus more hostnames for some tenants: the box's name
/// in the edge's own zone and the custom domains its owner proved
/// ([`crate::domains`]), keyed by tenant id.
///
/// Each extra hostname is a router of its own, `<id>-host-<n>` in sorted
/// order, pointing at the tenant's one service, with its own certificate.
/// One router per name rather than one `Host(a) || Host(b)` rule keeps a name
/// whose certificate cannot be issued from touching the others. Hosts for an
/// id that is not among `tenants` (not live) are ignored: no router may point
/// at a service that does not exist.
#[must_use]
pub fn desired_config_with_hosts(
    tenants: &[TenantView],
    extra_hosts: &BTreeMap<String, Vec<String>>,
) -> Files {
    let tunnel_json = tunnel_file(tenants);
    if tenants.is_empty() {
        // Traefik gets no routes, which the provider serves as `{}`.
        return Files {
            traefik: Routes::default(),
            tunnel_json,
        };
    }

    let mut sorted: Vec<&TenantView> = tenants.iter().collect();
    sorted.sort_by(|a, b| a.id.cmp(&b.id));

    // BTreeMap: stable order by id, so the bytes compare across runs.
    let mut routers: BTreeMap<String, TraefikRouter> = BTreeMap::new();
    let mut services: BTreeMap<String, TraefikService> = BTreeMap::new();

    let mut tcp = TcpRoutes::default();
    let contested = contested_names(&sorted, extra_hosts);

    for t in sorted {
        let id = t.id.clone();
        let host = t.hostname.clone();
        // The router names, each with its host: `<id>` for the box's own
        // name, `<id>-host-<n>` for each extra one in sorted order.
        let mut names: Vec<(String, String)> = vec![(id.clone(), host.clone())];
        if let Some(hosts) = extra_hosts.get(&t.id) {
            let mut hosts: Vec<&String> = hosts.iter().filter(|h| **h != host).collect();
            hosts.sort();
            hosts.dedup();
            for (n, extra) in hosts.into_iter().enumerate() {
                names.push((format!("{id}-host-{n}"), extra.clone()));
            }
        }
        names.retain(|(_, host)| !contested.contains(&host.to_ascii_lowercase()));
        let upstream = format!("http://127.0.0.1:{port}", port = t.tunnel_port);
        match &t.tls {
            // The edge ends TLS for the box, with a certificate of its own.
            // The HTTP-01 path is routed to it all the same, so a box can
            // get its own certificates before it asks for passthrough and
            // the move costs no moment without https.
            None => {
                for (name, host) in names {
                    routers.insert(format!("{name}-acme"), acme_router(&host, &id));
                    routers.insert(
                        name,
                        TraefikRouter {
                            rule: format!("Host(`{host}`)"),
                            service: id.clone(),
                            entry_points: vec!["websecure".to_string()],
                            middlewares: Vec::new(),
                            tls: Some(TraefikTls {
                                cert_resolver: Some("le".to_string()),
                                domains: vec![TraefikDomain { main: host }],
                            }),
                        },
                    );
                }
            }
            // The box ends TLS itself (`crate::passthrough`). Per name: the
            // ACME HTTP-01 path on `web`, so the box can prove the name and
            // renew its own certificate, and where the box says it holds
            // one, a passthrough router on `websecure`. A name the box holds no
            // certificate for yet gets no `websecure` router at all, rather
            // than one with the edge's certificate: an edge that never holds
            // a certificate for the name cannot read its traffic.
            Some(ready) => {
                for (name, host) in names {
                    routers.insert(format!("{name}-acme"), acme_router(&host, &id));
                    if ready.iter().any(|r| r.eq_ignore_ascii_case(&host)) {
                        tcp.routers.insert(
                            name,
                            TcpRouter {
                                rule: format!("HostSNI(`{host}`)"),
                                service: id.clone(),
                                entry_points: vec!["websecure".to_string()],
                                tls: TcpTls { passthrough: true },
                            },
                        );
                    }
                }
                tcp.services.insert(
                    id.clone(),
                    TcpService {
                        load_balancer: TcpLoadBalancer {
                            servers: vec![TcpServer {
                                address: format!(
                                    "127.0.0.1:{}",
                                    t.serve_port.unwrap_or(t.tunnel_port)
                                ),
                            }],
                        },
                    },
                );
            }
        }
        services.insert(
            id.clone(),
            TraefikService {
                load_balancer: TraefikLoadBalancer {
                    servers: vec![TraefikServer { url: upstream }],
                },
            },
        );
    }

    Files {
        traefik: Routes {
            routers,
            middlewares: BTreeMap::new(),
            services,
            tcp,
        },
        tunnel_json,
    }
}

/// The names more than one live tenant asks for, lower-cased. The registry
/// refuses a name another tenant holds, so this is the second line: a name
/// two boxes claim is routed to neither rather than to whichever sorts
/// first, which a box could otherwise pick by its id.
fn contested_names(
    tenants: &[&TenantView],
    extra_hosts: &BTreeMap<String, Vec<String>>,
) -> BTreeSet<String> {
    let mut claims: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for t in tenants {
        let extra = extra_hosts.get(&t.id).into_iter().flatten();
        for host in std::iter::once(&t.hostname).chain(extra) {
            claims
                .entry(host.to_ascii_lowercase())
                .or_default()
                .insert(&t.id);
        }
    }
    claims
        .into_iter()
        .filter(|(host, ids)| {
            let contested = ids.len() > 1;
            if contested {
                tracing::warn!(
                    target: Action::Reconcile.target(),
                    "routing {host} to nobody: {ids:?} all claim it",
                );
            }
            contested
        })
        .map(|(host, _)| host)
        .collect()
}

/// The router on plain `web` for Let's Encrypt's HTTP-01 requests for
/// `host`, to the box's service: the one path of a box's name the edge
/// carries without TLS (`crate::passthrough::ACME_PATH`).
fn acme_router(host: &str, service: &str) -> TraefikRouter {
    TraefikRouter {
        rule: format!(
            "Host(`{host}`) && PathPrefix(`{}`)",
            crate::passthrough::ACME_PATH
        ),
        service: service.to_string(),
        entry_points: vec!["web".to_string()],
        middlewares: Vec::new(),
        tls: None,
    }
}

/// The name in a `HostSNI(`<name>`)` rule, the only shape the registrar
/// writes.
fn host_sni(rule: &str) -> Option<String> {
    rule.strip_prefix("HostSNI(`")?
        .strip_suffix("`)")
        .map(str::to_string)
}

/// The tunnel's service file: `<id>` on the tenant's port, and `<id>:llm` on
/// its model port when it lends memory. JSON from a `BTreeMap`, so the same
/// tenants in any order give the same bytes.
fn tunnel_file(tenants: &[TenantView]) -> String {
    let loopback = |port| SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut file = ServerFile::default();
    for t in tenants {
        file.services.insert(
            t.id.clone(),
            ServerService {
                token: t.token.clone(),
                bind: loopback(t.tunnel_port),
            },
        );
        if let Some(port) = t.llm_port {
            file.services.insert(
                format!("{}:llm", t.id),
                ServerService {
                    token: t.token.clone(),
                    bind: loopback(port),
                },
            );
        }
    }
    let mut out = serde_json::to_string_pretty(&file).expect("a tunnel file serializes");
    out.push('\n');
    out
}

/// The routes of the virtual machines the market published (`crate::vms`):
/// one router per machine order, `Host(<host>)`, with its own certificate, to
/// that order's Service in the mesh. `routes` is `(hostname, service URL)`;
/// the router is named after the hostname's first label, the order's stem.
#[must_use]
pub fn vm_routes(routes: &[(String, String)]) -> Routes {
    let mut routers = BTreeMap::new();
    let mut services = BTreeMap::new();
    for (host, url) in routes {
        let name = host.split('.').next().unwrap_or(host).to_string();
        routers.insert(
            name.clone(),
            TraefikRouter {
                rule: format!("Host(`{host}`)"),
                service: name.clone(),
                entry_points: vec!["websecure".to_string()],
                middlewares: Vec::new(),
                tls: Some(TraefikTls {
                    cert_resolver: Some("le".to_string()),
                    domains: vec![TraefikDomain { main: host.clone() }],
                }),
            },
        );
        services.insert(
            name,
            TraefikService {
                load_balancer: TraefikLoadBalancer {
                    servers: vec![TraefikServer { url: url.clone() }],
                },
            },
        );
    }
    Routes {
        routers,
        middlewares: BTreeMap::new(),
        services,
        tcp: TcpRoutes::default(),
    }
}

/// One box behind this edge with Tor or I2P addresses
/// (`crate::hidden`): its id, the edge port of its tunnel, and the names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HiddenRoute {
    pub id: String,
    pub tunnel_port: u16,
    pub hosts: Vec<String>,
}

/// Traefik's routes for the boxes' Tor and I2P addresses, a source of the
/// provider document of its own: per box, one router on the plain
/// `losos-hidden` entry point and one on `losos-hidden-tls` with Traefik's
/// default certificate, both `Host(<onion>) || Host(<b32>)`, to a service of
/// their own at the box's tunnel port. Those entry points listen on
/// loopback, where only Tor and I2P connect, and no other router listens
/// there. No offline page: a visitor on Tor gets Traefik's own answer.
#[must_use]
pub fn hidden_routes(routes: &[HiddenRoute]) -> Routes {
    let mut out = Routes::default();
    for r in routes {
        if r.hosts.is_empty() {
            continue;
        }
        let mut hosts = r.hosts.clone();
        hosts.sort();
        hosts.dedup();
        let rule = hosts
            .iter()
            .map(|h| format!("Host(`{h}`)"))
            .collect::<Vec<_>>()
            .join(" || ");
        let service = format!("{}-hidden", r.id);
        out.routers.insert(
            service.clone(),
            TraefikRouter {
                rule: rule.clone(),
                service: service.clone(),
                entry_points: vec![crate::hidden::PLAIN_ENTRY_POINT.to_string()],
                middlewares: Vec::new(),
                tls: None,
            },
        );
        out.routers.insert(
            format!("{}-hidden-tls", r.id),
            TraefikRouter {
                rule,
                service: service.clone(),
                entry_points: vec![crate::hidden::TLS_ENTRY_POINT.to_string()],
                middlewares: Vec::new(),
                tls: Some(TraefikTls {
                    cert_resolver: None,
                    domains: Vec::new(),
                }),
            },
        );
        out.services.insert(
            service,
            TraefikService {
                load_balancer: TraefikLoadBalancer {
                    servers: vec![TraefikServer {
                        url: format!("http://127.0.0.1:{}", r.tunnel_port),
                    }],
                },
            },
        );
    }
    out
}

/// The hub a spoke relays through, as the uplink renderer needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UplinkTarget {
    /// The hub's tunnel, `host:port` (UDP).
    pub tunnel_endpoint: String,
    /// SHA-256 of the hub's tunnel certificate, pinned.
    pub pin: String,
    /// This spoke's own tenant token on the hub: every relayed service
    /// authenticates with it, because the spoke is the authenticated party.
    pub token: String,
}

/// One relayed box as the uplink carries it: the service name the hub
/// expects (`<spoke>.<box>`) and the spoke-local tunnel port that reaches
/// the box's own tunnel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UplinkService {
    pub name: String,
    pub local_port: u16,
}

/// Render the tunnel *client* file of a spoke's uplink: one service per
/// relayed box, `<spoke>.<box>`, delivered to the spoke-local port that box's
/// own tunnel serves, with the spoke's token. Deterministic (a `BTreeMap`),
/// so the reconciler's byte-compare is stable, and always a complete file.
#[must_use]
pub fn uplink_config(target: &UplinkTarget, services: &[UplinkService]) -> String {
    let file = ClientFile {
        remote: target.tunnel_endpoint.clone(),
        pin: target.pin.clone(),
        services: services
            .iter()
            .map(|s| {
                (
                    s.name.clone(),
                    ClientService {
                        token: target.token.clone(),
                        local: format!("127.0.0.1:{}", s.local_port),
                    },
                )
            })
            .collect(),
    };
    let mut out = serde_json::to_string_pretty(&file).expect("a tunnel file serializes");
    out.push('\n');
    out
}
