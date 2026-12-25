//! A box on an edge with open enrolment cannot take a hostname another box
//! holds: not by enrolling under it, not by renaming itself to it, and not
//! a name on the operator's whitelist. Each name keeps routing to its owner.

pub mod common;

use common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};

const THIRD_TOKEN: &str = "c0ffeec0ffeec0ffeec0ffeec0ffeec0ffeec0ffeec0ffeec0ffeec0ffeec0ff";

#[tokio::test]
async fn an_enrolled_box_cannot_take_another_boxs_hostname() {
    let edge = Edge::start_custom(
        "hostnames",
        &[TenantSpec::new("listed", "listed.losos.cfd", OTHER_TOKEN)],
        |opts, dir| {
            opts.set_enrol_dir(Some(dir.path_str("enrolled")));
        },
    )
    .await;

    let (status, body) = edge.register("victim", "victim.local", GOOD_TOKEN).await;
    assert_eq!(status, 200, "{body}");

    // A newcomer asking for the victim's name, or for a name
    // the whitelist lists, is not enrolled at all.
    for name in ["victim.local", "listed.losos.cfd"] {
        let (status, body) = edge.register("thief", name, THIRD_TOKEN).await;
        assert_eq!(status, 409, "{name}: {body}");
    }
    assert!(!edge.dir().join("enrolled").join("thief.token").exists());

    // Enrolled under its own name, it may not rename itself onto either.
    let (status, body) = edge.register("thief", "thief.local", THIRD_TOKEN).await;
    assert_eq!(status, 200, "{body}");
    for name in ["victim.local", "listed.losos.cfd"] {
        let (status, body) = edge.register("thief", name, THIRD_TOKEN).await;
        assert_eq!(status, 409, "{name}: {body}");
    }

    // The victim keeps its name, its router points at its own service, and
    // the whitelisted box still registers under its own.
    let (status, _) = edge.register("victim", "victim.local", GOOD_TOKEN).await;
    assert_eq!(status, 200);
    let (status, _) = edge
        .register("listed", "listed.losos.cfd", OTHER_TOKEN)
        .await;
    assert_eq!(status, 200);
    assert!(
        edge.wait_for(|| edge
            .traefik_yaml()
            .is_some_and(|y| y.contains("Host(`thief.local`)")))
            .await,
        "{:?}",
        edge.traefik_yaml()
    );
    let routes: serde_json::Value =
        serde_json::from_str(&edge.traefik_yaml().unwrap_or_default()).unwrap();
    let services_for = |name: &str| -> Vec<String> {
        let mut found = Vec::new();
        for kind in [&routes["http"]["routers"], &routes["tcp"]["routers"]] {
            for router in kind.as_object().into_iter().flat_map(|m| m.values()) {
                if router["rule"].as_str().unwrap_or("").contains(name) {
                    found.push(router["service"].as_str().unwrap_or("").to_string());
                }
            }
        }
        found
    };
    assert!(services_for("victim.local").iter().all(|s| s == "victim"));
    assert_ne!(services_for("victim.local"), [] as [std::string::String; 0]);
    assert!(services_for("listed.losos.cfd")
        .iter()
        .all(|s| s == "listed"));

    edge.shutdown().await;
}
