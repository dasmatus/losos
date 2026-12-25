//! Store manifests to registry entries, and the installed-list adapter.
use super::*;
use crate::tag::mcps::{store_installed, Registry};
use serde_json::json;

fn manifest(dir: &Path, id: &str, body: &Value, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dir.join("mcp")).unwrap();
    let path = dir.join("mcp").join(format!("{id}.json"));
    std::fs::write(&path, serde_json::to_vec(body).unwrap()).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
}

fn registry(slug: &str, display: &str) -> Value {
    json!({
        "slug": slug, "display": display, "enabled": true, "owner": "someone",
        "transport": { "type": "stdio", "command": "/nix/store/x-socat/bin/socat",
                       "args": ["-", "UNIX-CONNECT:/run/losos-store/x/mcp.sock"] }
    })
}

#[test]
fn store_manifests_become_entries_granted_where_they_were_installed() {
    let dir = std::env::temp_dir().join(format!("losos-mcps-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    manifest(
        &dir,
        "ins-a",
        &json!({ "target": "assistant", "assistantSlug": "helper", "registry": registry("ins-a", "Memory") }),
        0o644,
    );
    manifest(
        &dir,
        "ins-b",
        &json!({ "target": "box", "registry": registry("ins-b", "Time") }),
        0o644,
    );
    // Writable by others: never read, whatever it says.
    manifest(
        &dir,
        "ins-c",
        &json!({ "target": "box", "registry": registry("ins-c", "Evil") }),
        0o666,
    );
    // A secret in the arguments fails the entry's own check.
    let mut leaky = registry("ins-d", "Leaky");
    leaky["transport"]["args"] = json!(["--token=swordfish"]);
    manifest(
        &dir,
        "ins-d",
        &json!({ "target": "box", "registry": leaky }),
        0o644,
    );

    let entries = StoreDir::at(&dir).entries(None);
    let slugs: Vec<&str> = entries.iter().map(|e| e.slug().as_str()).collect();
    assert_eq!(slugs, ["ins-a", "ins-b"]);
    assert!(entries.iter().all(|e| *e.owner() == "everyone"));
    assert!(entries[0].grants("helper") && !entries[0].grants("other"));
    assert!(entries[1].grants("helper") && entries[1].grants("other"));

    // Owned by someone else than the uid asked for: skipped.
    assert_eq!(
        StoreDir::at(&dir).entries(Some(u32::MAX)),
        [] as [crate::tag::mcps::McpEntry; 0]
    );

    // A slug the registry already holds keeps the registry's entry.
    let mut kept = Registry::default();
    kept.entries_mut()
        .push(serde_json::from_value(registry("ins-a", "Mine")).unwrap());
    kept.merge_store(entries);
    assert_eq!(kept.entries().len(), 2);
    assert_eq!(*kept.find("ins-a").unwrap().display(), "Mine");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_store_installed_adapter_reads_lososds_own_file() {
    let dir = std::env::temp_dir().join(format!("losos-store-installed-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("store.json");
    std::fs::write(
        &file,
        serde_json::to_vec(&json!({
            "installed": [
                { "id": "ins-1", "itemId": "service:dockerhub:postgres", "kind": "service",
                  "name": "postgres", "source": "Docker Hub", "publisher": "Docker Official Images",
                  "target": "box", "values": { "POSTGRES_PASSWORD": "hunter2" } },
                { "id": "ins-2", "itemId": "mcp:curated:time", "kind": "mcp", "name": "time",
                  "source": "LosOS", "publisher": "x", "target": "box" }
            ],
            "shares": []
        }))
        .unwrap(),
    )
    .unwrap();
    std::env::set_var("LOSOS_STORE_INSTALLED_FILE", &file);
    let answer = store_installed();
    std::env::remove_var("LOSOS_STORE_INSTALLED_FILE");
    assert_eq!(answer["total"], 1);
    assert_eq!(answer["items"][0]["id"], "ins-1");
    assert!(
        !answer.to_string().contains("hunter2"),
        "values never reach a turn"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
