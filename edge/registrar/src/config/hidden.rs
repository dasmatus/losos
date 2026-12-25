//! The routes of the box's Tor and I2P addresses.

use super::{
    HiddenRoute, Routes, TraefikLoadBalancer, TraefikRouter, TraefikServer, TraefikService,
    TraefikTls,
};

/// The routes of the box's Tor and I2P addresses.
pub struct Hidden;

impl Hidden {
    /// Traefik's routes for the boxes' Tor and I2P addresses, a source of the
    /// provider document of its own: per box, one router on the plain
    /// `losos-hidden` entry point and one on `losos-hidden-tls` with Traefik's default
    /// certificate, both `Host(<onion>) || Host(<b32>)`, to a service of their
    /// own at the box's tunnel port.
    // Those entry points listen on loopback, where only Tor and I2P connect,
    // and no other router listens there. No offline page: a visitor on Tor
    // gets Traefik's own answer.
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
}
