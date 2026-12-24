//! How a visitor reaches a rented machine.

use std::collections::BTreeMap;

use super::{
    Routes, TcpRoutes, TraefikDomain, TraefikLoadBalancer, TraefikRouter, TraefikServer,
    TraefikService, TraefikTls,
};

impl Routes {
    /// The routes of the virtual machines the market published (`crate::vms`):
    /// one router per machine order, `Host(<host>)`, with its own certificate, to
    /// that order's replicas. `machines` is `(hostname, one URL per replica)`;
    /// the router is named after the hostname's first label, the order's stem.
    #[must_use]
    pub fn to_machines(machines: &[(String, Vec<String>)]) -> Routes {
        let mut routers = BTreeMap::new();
        let mut services = BTreeMap::new();
        for (host, urls) in machines {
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
                        servers: urls
                            .iter()
                            .cloned()
                            .map(|url| TraefikServer { url })
                            .collect(),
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
}
