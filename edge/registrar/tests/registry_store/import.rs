//! Taking in another registry's snapshot.

use super::RANGE;
use crate::common::TempDir;
use losos_registrar::Registry;

/// Import validates what it loads the way `load` does: a port outside the
/// range and a malformed window are dropped, not trusted.
#[tokio::test]
async fn import_drops_what_load_would_drop() {
    use losos_registrar::{ComputeWindow, Snapshot, SnapshotTenant};
    let ttl = std::time::Duration::from_mins(2);
    let dir = TempDir::new("snapshot-validate");
    let registry = Registry::new(dir.join("r.json"), RANGE);
    let mut snapshot = Snapshot::default();
    snapshot.tenants_mut().insert(
        "out-of-range".to_string(),
        SnapshotTenant::build()
            .hostname("x.losos.cfd".to_string())
            .tunnel_port(1)
            .seen_ago_secs(0)
            .idle(None)
            .via(None)
            .done(),
    );
    snapshot.tenants_mut().insert(
        "fine".to_string(),
        SnapshotTenant::build()
            .hostname("fine.losos.cfd".to_string())
            .tunnel_port(50007)
            .seen_ago_secs(0)
            .idle(Some((true, 0)))
            .via(None)
            .done(),
    );
    snapshot.compute_windows_mut().insert(
        "fine".to_string(),
        ComputeWindow::default()
            .with_share_compute(true)
            .with_window_start("25:00".to_string())
            .with_window_end("07:00".to_string())
            .with_tz("UTC".to_string()),
    );
    registry.import(snapshot, ttl).await;
    let views = registry.views().await;
    assert_eq!(views.len(), 1);
    assert_eq!(
        (views[0].id().as_str(), views[0].tunnel_port()),
        ("fine", 50007)
    );
    assert!(registry.compute_windows().await.is_empty());
}
