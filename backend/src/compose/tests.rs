//! What a Compose file becomes, and what is refused.

use super::*;

mod labels;
mod shares;

fn ctx() -> ShapeCtx {
    ShapeCtx {
        release: "board".into(),
        run_as: RunAs::Notshared,
        reserved: vec![8082, 3000],
        taken: vec![(9000, "other".into())],
    }
}

fn compose(doc: Value) -> Result<Project, Refusal> {
    shape_compose(
        doc,
        &ctx(),
        &[
            "site/index.html".into(),
            "app.env".into(),
            "db-password".into(),
        ],
    )
}

#[test]
fn a_compose_service_runs_on_the_host_network_as_notshared_and_nothing_more() {
    let p = compose(json!({
        "x-losos": { "title": "Board", "port": 8080 },
        "services": {
            "web": {
                "image": "docker.io/library/nginx:1.27-alpine",
                "user": "0",
                "container_name": "mine",
                "ports": ["80:8080"],
                "environment": { "MODE": "prod", "WORKERS": 4, "UNSET": null },
                "volumes": ["data:/var/lib/board", "./site:/usr/share/nginx/html:ro", "/tmp/cache"],
                "depends_on": ["db"],
            },
            "db": {
                "image": "docker.io/library/postgres:17",
                "expose": [5432],
                "environment": ["POSTGRES_PASSWORD=secret", "FROM_SHELL"],
                "restart": "always",
            },
        },
        "volumes": { "data": {} },
    }))
    .unwrap();
    let web = &p.compose["services"]["web"];
    assert_eq!(web["user"], "1000:1000");
    assert_eq!(web["cap_drop"], json!(["ALL"]));
    assert_eq!(web["extra_hosts"], json!(["web:127.0.0.1", "db:127.0.0.1"]));
    assert!(web.get("container_name").is_none());
    assert!(web.get("ports").is_none());
    assert_eq!(
        web["environment"],
        json!({ "MODE": "prod", "WORKERS": "4" })
    );
    assert_eq!(
        web["volumes"],
        json!([
            { "type": "bind", "source": "/home/notshared/data/apps/board/data", "target": "/var/lib/board", "read_only": false },
            { "type": "shipped", "source": "site", "target": "/usr/share/nginx/html", "read_only": true },
            { "type": "volume", "target": "/tmp/cache" },
        ])
    );
    let db = &p.compose["services"]["db"];
    assert_eq!(db["restart"], "always");
    assert_eq!(db["environment"], json!({ "POSTGRES_PASSWORD": "secret" }));
    assert_eq!(p.mounted, BTreeSet::from(["site".to_string()]));
    assert_eq!(p.listeners.len(), 2);
    assert_eq!(p.dirs, vec!["/home/notshared/data/apps/board/data"]);
    assert_eq!(p.ports, vec![5432, 8080]);
    assert_eq!(p.primary, Some(8080));
}

#[test]
fn the_box_picks_the_web_port_when_the_app_names_none() {
    let p = compose(json!({ "services": {
        "api": { "image": "a", "expose": ["7000"] },
        "ui": { "image": "b", "ports": [{ "target": 8443, "published": 443 }, "5353:5353/udp"] },
    }}))
    .unwrap();
    assert_eq!(p.ports, vec![7000, 8443]);
    // A service called ui or web is the one with the page.
    assert_eq!(p.primary, Some(8443));
}

#[test]
fn what_reaches_past_the_rules_refuses_with_the_service_named() {
    for (svc, why) in [
        (json!({ "image": "a", "privileged": true }), "privileged"),
        (json!({ "image": "a", "cap_add": ["NET_ADMIN"] }), "cap_add"),
        (json!({ "image": "a", "devices": ["/dev/sda"] }), "devices"),
        (json!({ "image": "a", "pid": "host" }), "pid"),
        (
            json!({ "image": "a", "network_mode": "bridge" }),
            "network_mode",
        ),
        (json!({ "build": "." }), "build"),
        (
            json!({ "image": "a", "volumes": ["/etc:/host-etc"] }),
            "/etc",
        ),
        (json!({ "image": "a", "volumes": ["../up:/x"] }), "../up"),
        (
            json!({ "image": "a", "volumes": ["./missing:/x"] }),
            "does not ship",
        ),
        (
            json!({ "image": "a", "volumes": ["nodef:/x"] }),
            "does not define",
        ),
        (json!({ "image": "a", "ports": ["80"] }), "port 80"),
        (
            json!({ "image": "a", "ports": ["8082"] }),
            "keeps for itself",
        ),
        (
            json!({ "image": "a", "ports": ["9000"] }),
            "other already uses",
        ),
        (
            json!({ "image": "a", "env_file": "/etc/shadow" }),
            "does not ship",
        ),
    ] {
        let e = compose(json!({ "services": { "web": svc } })).unwrap_err();
        assert!(e.0.contains(why), "{why}: {e}");
    }
    let e = compose(json!({ "services": {}, "include": ["x.yaml"] })).unwrap_err();
    assert!(e.0.contains("include"), "{e}");
    let e = compose(
        json!({ "services": { "w": { "image": "a" } }, "volumes": { "v": { "external": true } } }),
    )
    .unwrap_err();
    assert!(e.0.contains("outside the app"), "{e}");
    let e = compose(
        json!({ "x-losos": { "images": ["/home/x.tar"] }, "services": { "w": { "image": "a" } } }),
    )
    .unwrap_err();
    assert!(e.0.contains("Nix store"), "{e}");
}

#[test]
fn nix_built_images_are_listed_for_loading() {
    let p = compose(json!({
        "x-losos": { "images": ["/nix/store/abc-board.tar.gz"] },
        "services": { "w": { "image": "losos.local/board:1" } },
    }))
    .unwrap();
    assert_eq!(p.images, vec!["/nix/store/abc-board.tar.gz"]);
}

#[test]
fn relative_paths_stay_inside_the_app() {
    assert_eq!(relative("./site/").as_deref(), Some("site"));
    assert_eq!(relative(".").as_deref(), Some(""));
    assert_eq!(relative("a/b").as_deref(), Some("a/b"));
    assert!(relative("../x").is_none());
    assert!(relative("a/../../x").is_none());
    assert!(relative("/etc").is_none());
    assert!(relative("~/x").is_none());
}

#[test]
fn a_service_name_has_room_beside_the_stacks() {
    let named = |name: &str| compose(json!({ "services": { name: { "image": "a" } } }));
    assert!(named(&"w".repeat(53)).is_ok());
    let e = named(&"w".repeat(54)).unwrap_err();
    assert!(e.0.contains("53 characters"), "{e}");
}

#[test]
fn a_page_port_no_service_lists_makes_every_service_a_listener() {
    let p = compose(json!({
        "x-losos": { "port": 8080 },
        "services": { "one": { "image": "a" }, "two": { "image": "b", "expose": [7000] } },
    }))
    .unwrap();
    assert_eq!(p.listeners.len(), 2);
}
