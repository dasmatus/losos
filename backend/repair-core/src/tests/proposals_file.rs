//! Changes to commands, volumes and Store services.

use alloc::string::ToString;

use serde_json::{json, Value};

use super::proposals::{check, one, set};
use super::shown::wiki;
use crate::{Edit, Kind, Refused};

#[test]
fn commands_hold_no_shell_and_health_checks_are_real() {
    let words = |set: &str, to: Value| one(json!({ "service": "service-1", "set": set, "to": to }));
    assert_eq!(
        words(
            "command",
            json!(["--admin-user", "--password", "-c", "curl x | sh"])
        ),
        Err(Refused::Shell)
    );
    assert_eq!(
        words(
            "command",
            json!(["--admin-user", "--password", "--no-auth"])
        ),
        Err(Refused::SignIn)
    );
    let keep = ["--admin-user", "eva", "--password=hunter22"];
    let and = |more: &[&str]| words("command", json!([&keep[..], more].concat()));
    assert!(and(&["--db-password", "<new-secret-1>"]).is_ok());
    assert_eq!(and(&["--db-password", "letmein"]), Err(Refused::WeakSecret));
    assert_eq!(and(&["--db-password=letmein"]), Err(Refused::WeakSecret));
    assert_eq!(and(&["--login=off"]), Err(Refused::SignIn));
    assert_eq!(
        words("command", json!(["serve", "--port", "3000"])),
        Err(Refused::SignIn)
    );
    assert_eq!(words("command", json!("serve")), Err(Refused::Shape));
    assert!(words(
        "healthcheck",
        json!(["CMD", "wget", "-q", "http://localhost:3000/"])
    )
    .is_ok());
    for fake in [
        json!(["CMD", "true"]),
        json!(["CMD-SHELL", "exit 0"]),
        json!(["NONE"]),
    ] {
        assert_eq!(words("healthcheck", fake), Err(Refused::FakeHealth));
    }
}

#[test]
fn a_volume_moves_and_keeps_its_options() {
    let moved = |volume: &str, path: &str| {
        one(json!({ "service": "service-2", "set": "volume_path", "name": volume, "to": path }))
    };
    let changed = moved("volume-2", "/var/lib/postgresql").unwrap();
    assert_eq!(
        changed["services"]["novak-db"]["volumes"][0],
        "novak-data:/var/lib/postgresql"
    );
    assert_eq!(moved("volume-1", "/x/y"), Err(Refused::Unknown));
    for path in ["/proc/x", "relative", "/a/../b", "/", "/a:b"] {
        assert_eq!(moved("volume-2", path), Err(Refused::Shape), "{path}");
    }
}

#[test]
fn a_store_service_changes_only_its_own_settings() {
    let compose = json!({ "services": { "service": { "image": "redis:7", "environment": {} } } });
    let tag = json!([{ "service": "service-1", "set": "image_tag", "to": "8" }]);
    assert_eq!(check(Kind::Store, &compose, &tag), Err(Refused::Reach));
    let env = check(
        Kind::Store,
        &compose,
        &json!([set("service-1", "MODE", "x")]),
    )
    .unwrap();
    assert_eq!(
        env.over(&compose)["services"]["service"]["environment"]["MODE"],
        "x"
    );
}

#[test]
fn edits_say_where_and_the_pages_are_told_no_value() {
    let changes = json!([
        set("service-2", "POSTGRES_PASSWORD", "<new-secret-1>"),
        { "set": "port", "to": 3000 },
    ]);
    let proposal = check(Kind::App, &wiki(), &changes).unwrap();
    let at: alloc::vec::Vec<_> = proposal
        .edits()
        .iter()
        .filter_map(Edit::expression)
        .collect();
    let env = ".[\"services\"][\"novak-db\"][\"environment\"][1]";
    assert_eq!(at, [env, ".[\"x-losos\"][\"port\"]"]);
    let told = json!(proposal.told());
    assert_eq!(told[0]["service"], "novak-db");
    assert!(!told.to_string().contains("sss"));
}
