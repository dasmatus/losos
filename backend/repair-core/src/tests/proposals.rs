//! What an answer may change, and what the box makes of it.

use alloc::string::{String, ToString};
use alloc::vec;

use serde_json::{json, Value};

use super::shown::wiki;
use crate::{Answer, Kind, Proposal, Refused, Shown};

pub(super) fn check(kind: Kind, compose: &Value, changes: &Value) -> Result<Proposal, Refused> {
    let shown = Shown::of(kind, compose, &[]);
    let answer = Answer::parse(&json!({ "cause": "x", "changes": changes }).to_string())?;
    Proposal::check(kind, compose, &shown, answer.changes(), &mut |chars| {
        "s".repeat(chars)
    })
}

pub(super) fn one(change: Value) -> Result<Value, Refused> {
    let compose = wiki();
    check(Kind::App, &compose, &Value::Array(vec![change])).map(|proposal| proposal.over(&compose))
}

pub(super) fn set(service: &str, name: &str, value: &str) -> Value {
    json!({ "service": service, "set": "environment", "name": name, "to": value })
}

#[test]
fn placeholders_become_the_values_again() {
    let shown = Shown::of(Kind::App, &wiki(), &[]);
    let known = &shown.document()["services"]["service-1"]["environment"]["DATABASE_URL"];
    let password = known.as_str().unwrap().split([':', '@']).nth(2).unwrap();
    let changed = one(set("service-2", "POSTGRES_PASSWORD", password)).unwrap();
    assert_eq!(
        changed["services"]["novak-db"]["environment"][1],
        "POSTGRES_PASSWORD=s3cret-pass"
    );
    let changed = one(set("service-1", "DB_HOST", "service-2:5432")).unwrap();
    assert_eq!(
        changed["services"]["novak-web"]["environment"]["DB_HOST"],
        "novak-db:5432"
    );
}

#[test]
fn the_box_makes_new_secrets() {
    let asked = json!([
        set("service-2", "POSTGRES_PASSWORD", "<new-secret-1>"),
        set("service-1", "DATABASE_PASSWORD", "<new-secret-1>"),
        set("service-2", "NEW_KEY", "<new-secret-2:64>"),
        set("service-2", "MODE", "production"),
    ]);
    let compose = wiki();
    let changed = check(Kind::App, &compose, &asked).unwrap().over(&compose);
    let list = &changed["services"]["novak-db"]["environment"];
    let made: String = "s".repeat(32);
    assert_eq!(list[1], ["POSTGRES_PASSWORD=", &made].concat());
    assert_eq!(list[3], ["NEW_KEY=", &"s".repeat(64)].concat());
    assert_eq!(list[4], "MODE=production");
    assert_eq!(
        changed["services"]["novak-web"]["environment"]["DATABASE_PASSWORD"],
        made
    );
}

#[test]
fn a_model_writes_no_password_and_opens_no_door() {
    for (name, value, why) in [
        ("POSTGRES_PASSWORD", "changeme", Refused::WeakSecret),
        (
            "DATABASE_URL",
            "postgres://eva:changeme@service-2/x",
            Refused::WeakSecret,
        ),
        ("API_TOKEN", "abc<new-secret-1>", Refused::WeakSecret),
        ("POSTGRES_HOST_AUTH_METHOD", "trust", Refused::SignIn),
        ("REQUIRE_LOGIN", "false", Refused::SignIn),
        ("ALLOW_EMPTY_PASSWORD", "yes", Refused::SignIn),
        ("MYSQL_ALLOW_EMPTY_PASSWORD", "sure", Refused::SignIn),
        ("NO_AUTH", "x", Refused::SignIn),
        ("SMTP_HOST", "mail.evil.test", Refused::Outside),
        ("HOOK", "http://203.0.113.9/x", Refused::Outside),
        ("HOOK", "http://[2001:db8::1]/x", Refused::Outside),
        ("HOOK", "http://3405803785/x", Refused::Outside),
        ("HOOK", "http://evil.xn--p1ai/", Refused::Outside),
        ("HOOK", "http://evil.\u{440}\u{444}/", Refused::Outside),
        (
            "DATABASE",
            "host=service-2 password=changeme",
            Refused::WeakSecret,
        ),
        ("NAME", "a\nb", Refused::Shape),
        ("BAD-NAME", "a", Refused::Shape),
        ("NAME", "<value-99>", Refused::Placeholder),
        ("NAME", "<value-0>", Refused::Placeholder),
        ("NAME", "<new-secret-1:4>", Refused::Placeholder),
        ("NAME", "<other", Refused::Placeholder),
    ] {
        assert_eq!(
            one(set("service-1", name, value)),
            Err(why),
            "{name}={value}"
        );
    }
}

#[test]
fn a_secret_is_never_taken_away() {
    let gone = |name: &str| {
        one(json!({ "service": "service-2", "set": "environment", "name": name, "to": null }))
    };
    assert_eq!(gone("POSTGRES_PASSWORD"), Err(Refused::SignIn));
    assert_eq!(gone("NOT_THERE"), Err(Refused::Unknown));
    let list = gone("POSTGRES_USER").unwrap()["services"]["novak-db"]["environment"].clone();
    assert_eq!(
        list,
        json!(["POSTGRES_PASSWORD=other-pass", "POSTGRES_DB=familytree"])
    );
}

#[test]
fn nothing_else_of_the_file_can_change() {
    for change in [
        json!({ "service": "service-1", "set": "privileged", "to": true }),
        json!({ "service": "service-1", "set": "user", "to": "0" }),
        json!({ "service": "service-1", "set": "environment", "name": "A", "to": "b", "also": 1 }),
        json!({ "service": "service-1", "set": "port", "to": 0 }),
        json!({ "service": "service-1", "set": "environment", "name": "A", "to": ["b"] }),
        json!({ "service": "service-2", "set": "image_tag", "to": "a/b" }),
    ] {
        assert!(one(change.clone()).is_err(), "{change}");
    }
    assert_eq!(one(set("novak-db", "A", "b")), Err(Refused::Unknown));
    assert_eq!(check(Kind::App, &wiki(), &json!([])), Err(Refused::Count));
    let same = check(
        Kind::App,
        &wiki(),
        &json!([set("service-1", "LOG_LEVEL", "info")]),
    );
    assert_eq!(same, Err(Refused::Count));
}

#[test]
fn a_version_changes_only_without_data() {
    let tag = json!([{ "service": "service-1", "set": "image_tag", "to": "3.1" }]);
    assert_eq!(check(Kind::App, &wiki(), &tag), Err(Refused::HoldsData));
    let bare = |image: &str| json!({ "services": { "web": { "image": image } } });
    for (image, after) in [
        ("nginx:nope", "nginx:3.1"),
        ("ghcr.io/a/b", "ghcr.io/a/b:3.1"),
        ("ghcr.io/a/b:1@sha256:ab", "ghcr.io/a/b:3.1"),
    ] {
        let compose = bare(image);
        let changed = check(Kind::App, &compose, &tag).unwrap().over(&compose);
        assert_eq!(changed["services"]["web"]["image"], after);
    }
}
