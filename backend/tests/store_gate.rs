//! The store's add-on gate and how catalogue entries become what the sync
//! worker runs.

use losos_ctl::fake::FakeLosos;
use losos_ctl::store::{self, InstallRequest};
use serde_json::{json, Value};

fn install_doc(item: &str, target: &str) -> Value {
    json!({ "itemId": item, "target": target })
}

#[test]
fn an_add_on_needs_a_primary_or_tertiary_connection() {
    let request = InstallRequest::parse(&install_doc("mcp:curated:memory", "box")).unwrap();
    for (env, marker, reason) in [
        (None, false, "noEdge"),
        (
            Some("LOSOS_EDGE_PATH_URL=https://edge.example\nLOSOS_EDGE_PATH_TIER=tertiary\n"),
            true,
            "noEdge",
        ),
        (
            Some("LOSOS_EDGE_PATH_URL=http://gw.local:8443\nLOSOS_EDGE_PATH_TIER=secondary\n"),
            false,
            "secondaryPath",
        ),
    ] {
        let mut fake = FakeLosos::new();
        fake.set_gate(losos_gate::Gate::decide(env, marker));
        let refused = store::cmd_install(&mut fake, &request, true).unwrap_err();
        let closed = refused
            .downcast_ref::<store::Closed>()
            .expect("a closed gate is its own error");
        assert_eq!(closed.reason(), Some(reason));
        assert!(fake.store().installed().is_empty(), "nothing is recorded");
    }

    // Services and skills do not need the edge.
    let mut fake = FakeLosos::new();
    fake.set_gate(losos_gate::Gate::decide(None, true));
    let service = InstallRequest::parse(&install_doc("service:dockerhub:postgres", "box")).unwrap();
    let one = store::cmd_install(&mut fake, &service, true).unwrap();
    assert_eq!(one.runtime().as_deref(), Some("dockerhub"));
    assert_eq!(
        one.package().as_deref(),
        Some("docker.io/library/postgres:latest")
    );

    // Primary opens it as tertiary does.
    fake.set_gate(losos_gate::Gate::decide(
        Some("LOSOS_EDGE_PATH_URL=https://edge.example\nLOSOS_EDGE_PATH_TIER=primary\n"),
        false,
    ));
    assert!(store::cmd_install(&mut fake, &request, false).is_ok());
}

#[test]
fn every_curated_entry_resolves_to_something_the_sync_worker_runs() {
    let mut fake = FakeLosos::new();
    let mcps = store::Catalogue::mcps(&mut fake, store::Look::Now);
    assert!(mcps.total() >= 5, "the fallback lists the curated MCPs");
    for item in mcps.items() {
        let launch = store::Launch::of(item).expect("a listed MCP has a launch");
        assert!(
            matches!(launch.runtime().as_str(), "npm" | "pip" | "cargo" | "oci"),
            "{}",
            item.id()
        );
        assert!(
            !launch.command().is_empty(),
            "a curated MCP names its program: {}",
            item.id()
        );
    }
    let services = store::Catalogue::services();
    for item in services.items() {
        let launch = store::Launch::of(item).expect("a listed service has an image");
        assert_eq!(launch.runtime().as_str(), "dockerhub");
        assert!(
            launch.package().starts_with("docker.io/") || launch.package().starts_with("ghcr.io/"),
            "{}",
            launch.package()
        );
    }
}
