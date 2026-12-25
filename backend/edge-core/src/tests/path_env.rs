//! The env file of the tunnel units, and when they are driven.

use crate::{Drive, PathEnv};
use losos_edge_path::{EdgePath, Source, Tier};
use std::string::ToString;

#[test]
fn only_a_move_between_clusters_runs_the_mesh_join_again() {
    let env = |cluster: Option<&str>, url: &str| {
        PathEnv::render(
            &EdgePath::build()
                .name("gw".into())
                .url(url.into())
                .source(Source::Lan)
                .tunnel("gw.local:2333".into())
                .tier(if cluster.is_some() {
                    Tier::Secondary
                } else {
                    Tier::Tertiary
                })
                .cluster(cluster.map(str::to_string))
                .member(None)
                .official_cluster(None)
                .done(),
            None,
        )
    };
    let a = env(Some("office"), "http://gw-a.local:8443");
    let b = env(Some("office"), "http://gw-b.local:8443");
    let lab = env(Some("lab"), "http://gw-z.local:8443");
    let hub = env(None, "https://edge.losos.cfd");
    assert!(a.contains("LOSOS_EDGE_PATH_CLUSTER=office\n"));
    assert_eq!(PathEnv::Tier.value_in(&a), Some("secondary"));
    assert_eq!(PathEnv::Tier.value_in(&hub), Some("tertiary"));
    assert!(
        !PathEnv::moved_cluster(Some(&a), Some(&b)),
        "failover inside office"
    );
    assert!(
        !PathEnv::moved_cluster(Some(&a), Some(&hub)),
        "out to tertiary"
    );
    assert!(
        !PathEnv::moved_cluster(Some(&hub), Some(&a)),
        "back from tertiary"
    );
    assert!(
        !PathEnv::moved_cluster(None, Some(&a)),
        "first path after boot"
    );
    assert!(
        PathEnv::moved_cluster(Some(&a), Some(&lab)),
        "the owner moved it"
    );
}

#[test]
fn the_env_file_and_the_drive_decision() {
    let path = EdgePath::build()
        .name("gateway".into())
        .url("http://gw.local:8443".into())
        .source(Source::Lan)
        .tunnel("gw.local:2333".into())
        .tier(Tier::Secondary)
        .cluster(None)
        .member(None)
        .official_cluster(None)
        .done();
    let env = PathEnv::render(
        &path,
        Some("/var/secrets/losos-edge-pins/gw.local_8443.pin"),
    );
    assert_eq!(
        env,
        "LOSOS_EDGE_PATH_URL=http://gw.local:8443\n\
         LOSOS_EDGE_PATH_TUNNEL=gw.local:2333\n\
         LOSOS_EDGE_PATH_SOURCE=lan\n\
         LOSOS_EDGE_PATH_TIER=secondary\n\
         LOSOS_EDGE_PATH_TUNNEL_PIN=/var/secrets/losos-edge-pins/gw.local_8443.pin\n"
    );
    assert!(!PathEnv::render(&path, None).contains("PIN"));
    assert_eq!(
        PathEnv::pin_file_name("http://gw.local:8443"),
        "gw.local_8443.pin"
    );
    assert_eq!(
        PathEnv::pin_file_name("http://[fe80::1]:8443"),
        "fe80__1__8443.pin"
    );

    // First scan after boot with a path: start the units against it.
    assert_eq!(Drive::decide(None, false, Some(&env)), Drive::Restart);
    // Same path again (a daemon restart mid-rebuild included): nothing.
    assert_eq!(Drive::decide(Some(&env), false, Some(&env)), Drive::Nothing);
    // The path moved: restart.
    assert_eq!(
        Drive::decide(Some("other"), false, Some(&env)),
        Drive::Restart
    );
    // The edge went away: stop once, then nothing while it stays away.
    assert_eq!(Drive::decide(Some(&env), false, None), Drive::Stop);
    assert_eq!(Drive::decide(None, true, None), Drive::Nothing);
    // It came back: the units were stopped, so start them.
    assert_eq!(Drive::decide(None, true, Some(&env)), Drive::Restart);
}
