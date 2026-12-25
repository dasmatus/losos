//! The labels a service keeps.

use super::*;

#[test]
fn an_app_cannot_write_the_boxs_own_labels() {
    let p = compose(json!({ "services": {
        "web": { "image": "a", "labels": {
            "com.example.team": "board",
            "traefik.http.routers.steal.entrypoints": "port-30000",
            "losos.app": "other",
        }},
        "db": { "image": "b", "labels": ["traefik.enable=true", "tier=db"] },
    }}))
    .unwrap();
    assert_eq!(
        p.compose()["services"]["web"]["labels"],
        json!({ "com.example.team": "board", "losos.app": "board" })
    );
    assert_eq!(
        p.compose()["services"]["db"]["labels"],
        json!({ "tier": "db", "losos.app": "board" })
    );
}

#[test]
fn labels_that_are_not_text_are_refused() {
    let e = compose(json!({
        "services": { "web": { "image": "a", "labels": { "n": { "deep": 1 } } } },
    }))
    .unwrap_err();
    assert!(e.value().contains("label n"), "{e}");
    let e = compose(json!({ "services": { "web": { "image": "a", "labels": 3 } } })).unwrap_err();
    assert!(e.value().contains("labels strangely"), "{e}");
}
