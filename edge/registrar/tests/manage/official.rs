//! An official edge never manages boxes: one asked to does not start.

use losos_registrar::opts::ServeOpts;
use std::sync::{Arc, Mutex};

use super::super::common::Edge;
use super::super::ManageOpts;

#[tokio::test]
async fn an_official_edge_asked_to_manage_boxes_does_not_start() {
    let kept: Arc<Mutex<Option<ServeOpts>>> = Arc::default();
    let keep = kept.clone();
    // The same options run as a local gateway, so only `official` is at fault.
    let edge = Edge::start_custom("manage-official", &[], move |opts, dir| {
        opts.set_manage(Some(
            ManageOpts::build()
                .key_file(dir.path_str("manage-key"))
                .ui_dir(None)
                .traefik_metrics(None)
                .done(),
        ));
        *keep.lock().unwrap() = Some(opts.clone());
    })
    .await;
    let mut opts = kept.lock().unwrap().take().unwrap();
    opts.set_official_cluster(Some("losos".to_string()));
    let refused = losos_registrar::server::build(opts).await.err().unwrap();
    let said = refused.to_string();
    assert!(said.contains("never manages boxes"), "{said}");
    drop(edge);
}
