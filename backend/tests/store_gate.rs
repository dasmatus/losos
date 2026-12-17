//! The store's add-on gate and how catalogue entries become what the sync
//! worker runs.

use losos_ctl::fake::FakeLosos;
use losos_ctl::store::{self, InstallRequest, StoreKind};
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
        fake.gate = losos_gate::Gate::decide(env, marker);
        let refused = store::cmd_install(&mut fake, &request, true).unwrap_err();
        let closed = refused
            .downcast_ref::<store::Closed>()
            .expect("a closed gate is its own error");
        assert_eq!(
            closed.0.reason.map(losos_gate::Reason::as_str),
            Some(reason)
        );
        assert!(fake.store.installed.is_empty(), "nothing is recorded");
    }

    // Services and skills do not need the edge.
    let mut fake = FakeLosos::new();
    fake.gate = losos_gate::Gate::decide(None, true);
    let service = InstallRequest::parse(&install_doc("service:dockerhub:postgres", "box")).unwrap();
    let one = store::cmd_install(&mut fake, &service, true).unwrap();
    assert_eq!(one.runtime.as_deref(), Some("dockerhub"));
    assert_eq!(
        one.package.as_deref(),
        Some("docker.io/library/postgres:latest")
    );

    // Primary opens it as tertiary does.
    fake.gate = losos_gate::Gate::decide(
        Some("LOSOS_EDGE_PATH_URL=https://edge.example\nLOSOS_EDGE_PATH_TIER=primary\n"),
        false,
    );
    assert!(store::cmd_install(&mut fake, &request, false).is_ok());
}

#[test]
fn every_curated_entry_resolves_to_something_the_sync_worker_runs() {
    let mut fake = FakeLosos::new();
    let mcps = store::mcps(&mut store::LososWire(&mut fake));
    assert!(mcps.total >= 5, "the fallback lists the curated MCPs");
    for item in &mcps.items {
        let launch = store::Launch::of(item).expect("a listed MCP has a launch");
        assert!(
            matches!(launch.runtime.as_str(), "npm" | "pip" | "cargo" | "oci"),
            "{}",
            item.id
        );
        assert!(
            !launch.command.is_empty(),
            "a curated MCP names its program: {}",
            item.id
        );
    }
    let services = store::services(&mut store::LososWire(&mut fake));
    for item in &services.items {
        let launch = store::Launch::of(item).expect("a listed service has an image");
        assert_eq!(launch.runtime.as_str(), "dockerhub");
        assert!(
            launch.package.starts_with("docker.io/"),
            "{}",
            launch.package
        );
    }
}

#[test]
fn install_references_translate_to_the_sync_workers_runtimes() {
    let item = |kind, install_ref: &str| store::StoreItem {
        id: "x".into(),
        kind,
        name: "x".into(),
        summary: String::new(),
        source: "MCPHub".into(),
        publisher: "x".into(),
        verified: None,
        category: None,
        install_ref: install_ref.into(),
        icon_url: None,
    };
    let runs = |kind, raw: &str| {
        store::Launch::of(&item(kind, raw)).map(|l| (l.runtime.as_str(), l.package))
    };
    assert_eq!(
        runs(StoreKind::Mcp, "npm:@scope/pkg@1.2.3"),
        Some(("npm", "@scope/pkg@1.2.3".into()))
    );
    assert_eq!(
        runs(StoreKind::Mcp, "pypi:mcp-server-time"),
        Some(("pip", "mcp-server-time".into()))
    );
    assert_eq!(
        runs(StoreKind::Mcp, "local:npx -y local-notes"),
        Some(("npm", "local-notes".into()))
    );
    assert_eq!(
        runs(StoreKind::Mcp, "uvx mcp-server-fetch"),
        Some(("pip", "mcp-server-fetch".into()))
    );
    assert_eq!(
        runs(StoreKind::Mcp, "docker:ghcr.io/acme/mcp:1"),
        Some(("oci", "ghcr.io/acme/mcp:1".into()))
    );
    assert_eq!(runs(StoreKind::Mcp, "https://github.com/acme/mcp"), None);
    assert_eq!(runs(StoreKind::Mcp, "mcphub:abc"), None);
    assert_eq!(runs(StoreKind::Mcp, "npm:bad name; rm -rf /"), None);
    assert_eq!(
        runs(StoreKind::Service, "postgres:latest"),
        Some(("dockerhub", "docker.io/library/postgres:latest".into()))
    );
    assert_eq!(
        runs(StoreKind::Service, "bitnami/redis"),
        Some(("dockerhub", "docker.io/bitnami/redis:latest".into()))
    );
    assert_eq!(runs(StoreKind::Service, "../../etc:latest"), None);
}
