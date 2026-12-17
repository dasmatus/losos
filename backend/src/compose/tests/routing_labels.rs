use super::*;

#[test]
fn an_app_without_a_lan_port_or_a_page_is_left_unrouted() {
    let own = ShapeCtx {
        front_port: None,
        ..ctx()
    };
    let p = shape_compose(
        json!({ "services": { "web": { "image": "a", "ports": ["8080"] } } }),
        &own,
        &[],
    )
    .unwrap();
    let l = &p.compose["services"]["web"]["labels"];
    assert_eq!(l["traefik.enable"], "false");
    assert_eq!(l["losos.app"], "board");
    assert!(l.get("traefik.http.routers.app-board.rule").is_none());

    // A worker with no port at all: nothing to route to.
    let p = compose(json!({ "services": { "worker": { "image": "a" } } })).unwrap();
    assert_eq!(
        p.compose["services"]["worker"]["labels"]["traefik.enable"],
        "false"
    );
}

#[test]
fn labels_that_are_not_text_are_refused() {
    let e = compose(json!({
        "services": { "web": { "image": "a", "labels": { "n": { "deep": 1 } } } },
    }))
    .unwrap_err();
    assert!(e.0.contains("label n"), "{e}");
    let e = compose(json!({ "services": { "web": { "image": "a", "labels": 3 } } })).unwrap_err();
    assert!(e.0.contains("labels strangely"), "{e}");
}
