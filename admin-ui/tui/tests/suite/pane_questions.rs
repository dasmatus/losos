// Gated like the panes' own tests: the TTY UI is not built for wasm32.
#![cfg(not(target_arch = "wasm32"))]

//! What the panes ask a box, put to its own schema: every read answers,
//! and every job reaches its route with the body the route takes.

use crate::common::fixtures::{box_route, box_route_edgeless, box_route_found_lan, Fixture};
use crate::common::Recorded;
use losos::tui::model::Job;
use losos::tui::panes::PaneId;
use losos::tui::resources::Resource;
use serde_json::{json, Value};

#[test]
fn every_read_of_every_pane_is_answered() {
    for route in [box_route, box_route_edgeless, box_route_found_lan] {
        let host = Fixture::new(route);
        for read in PaneId::BOX.iter().flat_map(|pane| pane.needs()) {
            let found = read.fetch(&host);
            assert!(matches!(found, Resource::Ok(_)), "{read:?}: {found:?}");
        }
    }
}

#[test]
fn every_job_reaches_its_route_with_its_body() {
    let edge = "http://edge.local:8443";
    let jobs = [
        (Job::Grow, "/api/grow", Value::Null),
        (
            Job::AddDisk {
                path: "/dev/vdb".into(),
                confirm: "vdb".into(),
            },
            "/api/storage/disks",
            json!({ "path": "/dev/vdb", "confirm": "vdb" }),
        ),
        (
            Job::RemoveApp("jellyfin".into()),
            "/api/apps/remove",
            json!({ "release": "jellyfin" }),
        ),
        (Job::SyncConfig, "/api/config/sync", Value::Null),
        (Job::UpdateConfig, "/api/config/update", Value::Null),
        (Job::RunBackup, "/api/backup/run", Value::Null),
        (
            Job::SetEdgePath {
                url: Some(edge.into()),
            },
            "/api/edge/path",
            json!({ "url": edge }),
        ),
        // The route forgets the edge on a null, and refuses a missing url.
        (
            Job::SetEdgePath { url: None },
            "/api/edge/path",
            json!({ "url": null }),
        ),
    ];
    for (job, path, body) in jobs {
        let host = Fixture::new(box_route);
        let done = job.run(&host);
        assert!(done.is_ok(), "{job:?}: {done:?}");
        assert_eq!(
            host.recorded(),
            [("POST".to_string(), path.to_string(), body)]
        );
    }
}
