//! The secrets, configs and settings files an app ships.

use super::*;

#[test]
fn secrets_and_env_files_are_files_the_app_ships() {
    let p = compose(json!({
        "services": { "db": {
            "image": "postgres",
            "env_file": ["./app.env"],
            "secrets": ["pw", { "source": "pw", "target": "/etc/pw" }],
        }},
        "secrets": { "pw": { "file": "./db-password" } },
    }))
    .unwrap();
    let db = &p.compose()["services"]["db"];
    assert_eq!(db["env_file"], json!(["app.env"]));
    assert_eq!(
        db["secrets"],
        json!([
            { "source": "pw", "target": "/run/secrets/pw" },
            { "source": "pw", "target": "/etc/pw" },
        ])
    );
    assert_eq!(p.compose()["secrets"], json!({ "pw": "db-password" }));
    assert_eq!(db.get("volumes"), None, "Swarm holds a secret, not a mount");
    let e = compose(json!({ "services": { "db": { "image": "p", "secrets": ["nope"] } } }))
        .unwrap_err();
    assert!(e.value().contains("does not define"), "{e}");
    let e = compose(json!({ "services": { "db": { "image": "p" } }, "secrets": { "pw": { "environment": "X" } } })).unwrap_err();
    assert!(e.value().contains("must be a file"), "{e}");
}
