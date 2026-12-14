//! The store API against both interpreters of the `Losos` trait: the fake,
//! which answers catalogue fetches from canned bodies, and the real file
//! backend in a throwaway state directory. No network, no daemon, no box.

use assert_fs::TempDir;
use losos_ctl::fake::FakeLosos;
use losos_ctl::io_backend::{IoLosos, Paths};
use losos_ctl::losos::Losos;
use losos_ctl::store::{self, Forbidden, InstallRequest, ShareRequest, StoreKind};
use serde_json::{json, Value};

fn paths_in(dir: &TempDir) -> Paths {
    Paths {
        state_dir: dir.path().join("state"),
        overrides_file: dir.path().join("overrides.nix"),
        flake_ref: "/etc/nixos#install".to_string(),
        config_dir: "/etc/nixos".into(),
        options_file: "/etc/losos/options.json".into(),
    }
}

/// The file backend reads the connection gate from the edge path files;
/// point every test at one tertiary path, written once, so an MCP install
/// on the file backend meets an open gate.
fn open_gate() {
    static ONCE: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    ONCE.get_or_init(|| {
        let path =
            std::env::temp_dir().join(format!("losos-store-tests-{}.env", std::process::id()));
        std::fs::write(
            &path,
            "LOSOS_EDGE_PATH_URL=https://edge.example\nLOSOS_EDGE_PATH_TIER=tertiary\n",
        )
        .unwrap();
        std::env::set_var("LOSOS_EDGE_PATH_FILE", &path);
        std::env::set_var("LOSOS_EDGE_NONE_FILE", path.with_extension("none"));
    });
}

fn install_doc(item: &str, target: &str) -> Value {
    json!({ "itemId": item, "target": target })
}

#[test]
fn one_install_is_one_record_with_its_own_id() {
    let mut fake = FakeLosos::new();
    let request = InstallRequest::parse(&install_doc("mcp:curated:filesystem", "box")).unwrap();
    let first = store::cmd_install(&mut fake, &request, false).unwrap();
    let second = store::cmd_install(&mut fake, &request, false).unwrap();

    assert_ne!(first.id, second.id, "each install must be its own record");
    assert_eq!(first.item_id, "mcp:curated:filesystem");
    assert_eq!(first.kind, StoreKind::Mcp);
    assert_eq!(first.target.as_str(), "box");
    assert_eq!(fake.store.installed.len(), 2);

    let removed = store::cmd_remove(&mut fake, &first.id, false).unwrap();
    assert!(removed.deleted);
    assert_eq!(fake.store.installed.len(), 1);
    assert_eq!(fake.store.installed[0].id, second.id);
    assert!(store::cmd_remove(&mut fake, &first.id, false).is_err());
}

#[test]
fn a_docker_service_needs_an_administrator() {
    let mut fake = FakeLosos::new();
    let request = InstallRequest::parse(&install_doc("service:dockerhub:postgres", "box")).unwrap();

    let refused = store::cmd_install(&mut fake, &request, false);
    assert!(
        refused.is_err(),
        "an ordinary user must not install a service"
    );
    assert!(refused.unwrap_err().downcast_ref::<Forbidden>().is_some());
    assert!(fake.store.installed.is_empty());

    let one = store::cmd_install(&mut fake, &request, true).unwrap();
    assert_eq!(one.kind, StoreKind::Service);
    assert_eq!(one.install_ref, "postgres:latest");
    assert_eq!(fake.store.installed.len(), 1);

    let kept = store::cmd_remove(&mut fake, &one.id, false);
    assert!(kept.is_err(), "an ordinary user must not remove a service");
    assert!(kept.unwrap_err().downcast_ref::<Forbidden>().is_some());
    assert_eq!(fake.store.installed.len(), 1);

    let removed = store::cmd_remove(&mut fake, &one.id, true).unwrap();
    assert!(removed.deleted);
    assert!(fake.store.installed.is_empty());
}

#[test]
fn a_hosted_remote_mcp_entry_is_rejected_by_both_sources() {
    // MCPHub: a cloud-only row and an install command that wraps a hosted
    // SaaS endpoint. Neither is an install on this box.
    let mcphub = r#"[
      {"id":"hosted","name":"Hosted Remote","installCommand":"npx mcp-remote https://mcp.linear.app/mcp"},
      {"id":"cloud","name":"Cloud Only","repositoryUrl":"https://linear.app"},
      {"id":"local","name":"Local Filesystem","packageName":"@modelcontextprotocol/server-filesystem","packageType":"npm"}
    ]"#;
    let items = store::parse_mcphub(mcphub);
    let ids: Vec<_> = items.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(ids, ["mcp:mcphub:local"]);

    // OpenChamber registry: hosted SaaS MCP endpoints, no local command.
    let registry = r#"export const CATALOG_ENTRIES: readonly CatalogEntry[] = [
  {
    id: 'linear',
    name: 'Linear',
    components: [{ kind: 'mcp', remote: { url: 'https://mcp.linear.app/mcp' } }],
  },
  {
    id: 'notion',
    name: 'Notion',
    components: [{ kind: 'mcp', remote: { url: 'https://mcp.notion.com/mcp' } }],
  },
];"#;
    let items = store::parse_openchamber(registry, &std::collections::BTreeMap::new());
    assert!(items.is_empty(), "hosted SaaS MCPs must not be offered");
}

#[test]
fn a_local_command_and_a_loopback_http_mcp_are_kept() {
    let registry = r#"export const CATALOG_ENTRIES: readonly CatalogEntry[] = [
  {
    id: 'local-notes',
    name: 'Local Notes',
    publisher: 'Local',
    components: [{ kind: 'mcp', auth: 'none', local: { command: ['npx', 'local-notes'] } }],
  },
  {
    id: 'own-service',
    name: 'Own Service',
    publisher: 'Local',
    components: [{ kind: 'mcp', remote: { url: 'http://127.0.0.1:8787/mcp' } }],
  },
  {
    id: 'notion',
    name: 'Notion',
    publisher: 'Notion',
    components: [{ kind: 'mcp', remote: { url: 'https://mcp.notion.com/mcp' } }],
  },
];"#;
    let items = store::parse_openchamber(registry, &std::collections::BTreeMap::new());
    assert_eq!(items.len(), 2);
    assert!(items
        .iter()
        .any(|i| i.install_ref == "local:npx local-notes"));
    assert!(items
        .iter()
        .any(|i| i.install_ref == "http://127.0.0.1:8787/mcp"));
    assert!(items.iter().all(|i| i.id != "mcp:openchamber:notion"));
}

#[test]
fn the_served_mcp_list_contains_no_hosted_entry() {
    let mut fake = FakeLosos::new();
    fake.store_responses.insert(
        store::MCPHUB_URL.to_string(),
        r#"[
          {"id":"hosted","name":"Hosted","installCommand":"npx mcp-remote https://mcp.linear.app/mcp"},
          {"id":"local","name":"Local Filesystem","packageName":"@modelcontextprotocol/server-filesystem","packageType":"npm"}
        ]"#
        .into(),
    );
    fake.store_responses.insert(
        store::OPENCHAMBER_REGISTRY_URL.to_string(),
        r#"export const CATALOG_ENTRIES: readonly CatalogEntry[] = [
  {
    id: 'notion',
    name: 'Notion',
    components: [{ kind: 'mcp', remote: { url: 'https://mcp.notion.com/mcp' } }],
  },
  {
    id: 'own-service',
    name: 'Own Service',
    components: [{ kind: 'mcp', remote: { url: 'http://127.0.0.1:8787/mcp' } }],
  },
];"#
        .into(),
    );

    let list = store::mcps(&mut store::LososWire(&mut fake));
    // The loopback service is not hosted, but it is not something the box
    // installs either (nothing to run), so only the package is listed.
    assert_eq!(list.total, 1);
    assert_eq!(
        list.items[0].install_ref,
        "npm:@modelcontextprotocol/server-filesystem"
    );
    assert!(list.items.iter().all(|i| {
        !i.install_ref.contains("mcp.linear.app") && !i.install_ref.contains("mcp.notion.com")
    }));
}

#[test]
fn a_skill_install_can_name_an_assistant_and_carry_checked_values() {
    let mut fake = FakeLosos::new();
    let doc = json!({
        "itemId": "skill:curated:architect", "target": "assistant",
        "assistantSlug": "main-bot", "values": {"path": "/srv/skills"}
    });
    let request = InstallRequest::parse(&doc).unwrap();
    let one = store::cmd_install(&mut fake, &request, false).unwrap();
    assert_eq!(one.kind, StoreKind::Skill);
    assert_eq!(one.assistant_slug.as_deref(), Some("main-bot"));
    assert_eq!(one.values, doc.get("values").cloned());
}

#[test]
fn sharing_creates_reads_lists_and_removes_one_token() {
    let mut fake = FakeLosos::new();
    let git = ShareRequest::parse(&json!({
        "itemId": "tag-skill:find", "mode": "git",
        "repoUrl": "git@github.com:me/private.git"
    }))
    .unwrap();
    let link = ShareRequest::parse(&json!({
        "itemId": "tag-assistant:main", "mode": "link",
        "expiresAt": "2030-01-01T00:00:00Z"
    }))
    .unwrap();

    let git_share = store::cmd_share(&mut fake, &git, true).unwrap();
    let link_share = store::cmd_share(&mut fake, &link, true).unwrap();
    assert_ne!(git_share.token, link_share.token);
    assert_eq!(
        git_share.repo_url.as_deref(),
        Some("git@github.com:me/private.git")
    );
    assert!(git_share.url.is_none() && git_share.signature.is_none());
    assert!(link_share
        .url
        .as_deref()
        .unwrap()
        .contains(&link_share.token));
    assert!(link_share
        .signature
        .as_deref()
        .unwrap()
        .starts_with("sha256:"));

    assert_eq!(
        store::get_share(&mut fake, &link_share.token).unwrap(),
        link_share
    );
    let list = store::shares(&mut fake).unwrap();
    assert_eq!(list.total, 2);
    assert_eq!(list.shares.len(), 2);

    let removed = store::remove_share(&mut fake, &git_share.token, true).unwrap();
    assert_eq!(removed.id, git_share.token);
    assert_eq!(store::shares(&mut fake).unwrap().total, 1);
    assert!(store::get_share(&mut fake, &git_share.token).is_err());
}

#[test]
fn an_expired_signed_link_cannot_be_read() {
    let mut fake = FakeLosos::new();
    fake.clock = chrono::DateTime::parse_from_rfc3339("2031-01-01T00:00:00Z")
        .unwrap()
        .timestamp() as u64;
    let request = ShareRequest::parse(&json!({
        "itemId": "tag-skill:find", "mode": "link",
        "expiresAt": "2030-01-01T00:00:00Z"
    }))
    .unwrap();
    let share = store::cmd_share(&mut fake, &request, true).unwrap();
    assert!(store::get_share(&mut fake, &share.token).is_err());
}

#[test]
fn sharing_needs_an_administrator() {
    let mut fake = FakeLosos::new();
    let request = ShareRequest::parse(&json!({
        "itemId": "tag-assistant:main", "mode": "link"
    }))
    .unwrap();
    let refused = store::cmd_share(&mut fake, &request, false);
    assert!(refused.is_err(), "an ordinary user must not share");
    assert!(refused.unwrap_err().downcast_ref::<Forbidden>().is_some());
    assert!(fake.store.shares.is_empty());

    let share = store::cmd_share(&mut fake, &request, true).unwrap();
    let kept = store::remove_share(&mut fake, &share.token, false);
    assert!(kept.is_err(), "an ordinary user must not revoke a share");
    assert!(kept.unwrap_err().downcast_ref::<Forbidden>().is_some());
    assert_eq!(fake.store.shares.len(), 1);
}

/// Compile-time pin of the access map. A merge that puts share create or
/// revoke back to signed-in fails here even if the runtime file read is
/// rewritten.
#[test]
fn share_routes_are_pinned_administrator_in_sections_json() {
    let sections: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/sections.json"
    )))
    .unwrap();
    let access = &sections["routes"];
    assert_eq!(
        access["POST /api/store/share"], "admin",
        "POST /api/store/share must stay administrator-only"
    );
    assert_eq!(
        access["DELETE /api/store/share/{token}"], "admin",
        "DELETE /api/store/share/{{token}} must stay administrator-only"
    );
}

#[test]
fn the_file_backend_writes_the_aggregate_and_one_file_per_install() {
    open_gate();
    let dir = TempDir::new().unwrap();
    let paths = paths_in(&dir);
    let backend = IoLosos::new(paths.clone());
    let request = InstallRequest::parse(&install_doc("mcp:curated:memory", "box")).unwrap();

    let record = backend
        .serialized(|b| store::cmd_install(b, &request, false))
        .unwrap();

    let aggregate: Value =
        serde_json::from_slice(&std::fs::read(paths.store_file()).unwrap()).unwrap();
    assert_eq!(aggregate["installed"].as_array().unwrap().len(), 1);
    assert_eq!(aggregate["shares"].as_array().unwrap().len(), 0);
    assert_eq!(
        aggregate.as_object().unwrap().len(),
        2,
        "exact aggregate shape"
    );

    let one: Value =
        serde_json::from_slice(&std::fs::read(paths.store_installed_file(&record.id)).unwrap())
            .unwrap();
    assert_eq!(one["id"], record.id);
    assert_eq!(one["kind"], "mcp");
    assert_eq!(one["source"], "MCPHub");
    assert_eq!(one["installRef"], "npm:@modelcontextprotocol/server-memory");
    assert_eq!(one["target"], "box");
    assert!(one.get("assistantSlug").is_none());
    assert!(one.get("values").is_none());
    assert!(one["installedAt"].as_str().unwrap().ends_with('Z'));
    // What the sync worker (modules/quadlets.nix) runs, resolved here.
    assert_eq!(one["runtime"], "npm");
    assert_eq!(one["package"], "@modelcontextprotocol/server-memory");
    assert_eq!(one["command"], json!(["mcp-server-memory"]));

    // A remove takes both the aggregate entry and the item's own file.
    backend
        .serialized(|b| store::cmd_remove(b, &record.id, false))
        .unwrap();
    assert!(!paths.store_installed_file(&record.id).exists());
    let after: Value = serde_json::from_slice(&std::fs::read(paths.store_file()).unwrap()).unwrap();
    assert!(after["installed"].as_array().unwrap().is_empty());
}

#[test]
fn concurrent_installs_each_keep_their_own_record() {
    open_gate();
    let dir = TempDir::new().unwrap();
    let paths = paths_in(&dir);
    let backend = IoLosos::new(paths.clone());
    let request = InstallRequest::parse(&install_doc("mcp:curated:filesystem", "box")).unwrap();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let b = backend.clone();
            let r = request.clone();
            std::thread::spawn(move || b.serialized(|l| store::cmd_install(l, &r, false)).unwrap())
        })
        .collect();
    let records: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    let ids: std::collections::BTreeSet<_> = records.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids.len(), 8, "a lost update would reuse an id");

    let aggregate: Value =
        serde_json::from_slice(&std::fs::read(paths.store_file()).unwrap()).unwrap();
    assert_eq!(aggregate["installed"].as_array().unwrap().len(), 8);
    assert_eq!(
        std::fs::read_dir(paths.store_dir().join("installed"))
            .unwrap()
            .count(),
        8
    );
}

#[test]
fn the_file_backend_refuses_a_loopback_or_plain_http_catalog_url() {
    let dir = TempDir::new().unwrap();
    let mut backend = IoLosos::new(paths_in(&dir));
    for bad in [
        "http://127.0.0.1:8082/api/state",
        "https://localhost/api",
        "https://192.168.1.1/api",
        "https://www.mcphub.ai@evil.example/x",
        "http://169.254.169.254/latest/meta-data/",
    ] {
        assert!(backend.store_fetch(bad, 1024, 1).is_err(), "{bad}");
    }
    assert!(store::validate_fetch_url(store::MCPHUB_URL).is_ok());
}

#[test]
fn the_wire_spec_and_access_map_name_every_store_route() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let schema: Value =
        serde_json::from_slice(&std::fs::read(root.join("schema.json")).unwrap()).unwrap();
    let routes = schema["http"]["routes"].as_object().unwrap();
    for route in [
        "GET /api/store/mcps",
        "GET /api/store/services",
        "GET /api/store/skills",
        "GET /api/store/installed",
        "POST /api/store/install",
        "DELETE /api/store/installed/{id}",
        "POST /api/store/share",
        "GET /api/store/share/{token}",
        "GET /api/store/shares",
        "DELETE /api/store/share/{token}",
    ] {
        assert!(
            routes.contains_key(route),
            "{route} is missing from schema.json"
        );
    }
    for def in [
        "storeItem",
        "storeList",
        "storeInstallRequest",
        "storeInstalled",
        "storeShare",
        "storeStateFile",
    ] {
        assert!(schema["$defs"].get(def).is_some(), "{def} is missing");
    }

    let sections: Value =
        serde_json::from_slice(&std::fs::read(root.join("sections.json")).unwrap()).unwrap();
    let access = sections["routes"].as_object().unwrap();
    assert_eq!(access["GET /api/store/mcps"], "signed-in");
    assert_eq!(access["GET /api/store/skills"], "signed-in");
    assert_eq!(access["GET /api/store/installed"], "signed-in");
    assert_eq!(access["POST /api/store/install"], "signed-in");
    assert_eq!(access["DELETE /api/store/installed/{id}"], "signed-in");
    assert_eq!(access["GET /api/store/services"], "admin");
    assert_eq!(access["POST /api/store/share"], "admin");
    assert_eq!(access["GET /api/store/shares"], "signed-in");
    assert_eq!(access["DELETE /api/store/share/{token}"], "admin");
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
        fake.gate = losos_gate::gate(env, marker);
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
    fake.gate = losos_gate::gate(None, true);
    let service = InstallRequest::parse(&install_doc("service:dockerhub:postgres", "box")).unwrap();
    let one = store::cmd_install(&mut fake, &service, true).unwrap();
    assert_eq!(one.runtime.as_deref(), Some("dockerhub"));
    assert_eq!(
        one.package.as_deref(),
        Some("docker.io/library/postgres:latest")
    );

    // Primary opens it as tertiary does.
    fake.gate = losos_gate::gate(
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
        let launch = store::launch_of(item).expect("a listed MCP has a launch");
        assert!(
            matches!(launch.runtime, "npm" | "pip" | "cargo" | "oci"),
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
        let launch = store::launch_of(item).expect("a listed service has an image");
        assert_eq!(launch.runtime, "dockerhub");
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
    let runs = |kind, raw: &str| store::launch_of(&item(kind, raw)).map(|l| (l.runtime, l.package));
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
