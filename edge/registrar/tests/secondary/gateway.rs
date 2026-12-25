//! A gateway for the tests.

use super::{HUB_PIN, SECRET, SITE_TOKEN};
use crate::common::TempDir;
use losos_registrar::opts::ServeOpts;
use losos_registrar::secondary::SecondaryOpts;
use serde_json::json;
use std::time::Duration;

/// A gateway: open enrolment, an uplink to `hub` under the site's tenant
/// row, and the cluster file naming it `member` of `office` with `peers`.
pub(super) fn gateway(
    hub: String,
    self_url: String,
    member: &'static str,
    peers: Vec<String>,
) -> impl FnOnce(&mut ServeOpts, &TempDir) + Send + 'static {
    move |opts, dir| {
        opts.set_enrol_dir(Some(dir.path_str("enrolled")));
        std::fs::write(dir.join("uplink.token"), SITE_TOKEN).unwrap();
        std::fs::write(dir.join("hub.pin"), HUB_PIN).unwrap();
        std::fs::write(
            dir.join("uplink.json"),
            serde_json::to_vec(&json!({
                "registrar_url": hub,
                "tunnel_endpoint": "hub.losos.cfd:2333",
                "id": "acme",
                "token_file": dir.path_str("uplink.token"),
                "pin_file": dir.path_str("hub.pin"),
            }))
            .unwrap(),
        )
        .unwrap();
        opts.set_uplink(Some(
            losos_registrar::relay::UplinkOpts::build()
                .file(dir.path_str("uplink.json"))
                .tunnel_config(dir.path_str("uplink-tunnel.json"))
                .interval(Duration::from_millis(100))
                .done(),
        ));
        std::fs::write(
            dir.join("cluster.json"),
            serde_json::to_vec(&json!({
                "name": "office",
                "member": member,
                "secret": SECRET,
                "peers": peers,
            }))
            .unwrap(),
        )
        .unwrap();
        opts.set_secondary(Some(
            SecondaryOpts::build()
                .file(dir.path_str("cluster.json"))
                .self_url(self_url)
                .self_tunnel(format!("{member}.local:2333"))
                .interval(Duration::from_millis(100))
                .done(),
        ));
    }
}
