//! The parts that touch files and what programs print.

use losos_repair_core::{Kind, Proposal, Shown};
use serde_json::{json, Value};

use super::fetch::Fetch;
use super::job::Job;
use super::settings::Settings;
use super::OnBox;

fn settings(values: &[(&str, &str)]) -> Option<bool> {
    let read = |name: &str| {
        let found = values.iter().find(|(one, _)| *one == name);
        found.map(|(_, value)| (*value).to_string())
    };
    Settings::read(read).map(|settings| settings.automatic())
}

#[test]
fn repairs_need_both_switches() {
    let on = [("LOSOS_AI_DISABLE", "0"), ("LOSOS_AI_REPAIR", "1")];
    assert_eq!(settings(&on), Some(false));
    assert_eq!(settings(&on[..1]), None);
    assert_eq!(settings(&on[1..]), None);
    assert_eq!(settings(&[]), None);
    assert_eq!(settings(&[("LOSOS_AI_DISABLE", "1"), on[1]]), None);
    assert_eq!(
        settings(&[on[0], on[1], ("LOSOS_REPAIR_AUTOMATIC", "1")]),
        Some(true)
    );
}

#[test]
fn a_registry_s_answer_is_read_from_curl() {
    let (reply, body) = Fetch::read(b"401 Bearer realm=\"https://x/token\"", b"{}");
    assert_eq!(body, "{}");
    let expected = "Bearer realm=\"https://x/token\"".to_string();
    assert_eq!(reply, losos_repair_core::Reply::new(401, expected));
    assert_eq!(
        Fetch::read(b"000 ", b"").0,
        losos_repair_core::Reply::default()
    );
}

fn proposal(kind: Kind, compose: &Value, changes: &Value) -> Proposal {
    let shown = Shown::of(kind, compose, &[]);
    let answer = json!({ "cause": "x", "changes": changes }).to_string();
    let answer = losos_repair_core::Answer::parse(&answer).unwrap();
    let mut draw = |chars: usize| "s".repeat(chars);
    Proposal::check(kind, compose, &shown, answer.changes(), &mut draw).unwrap()
}

fn setting(name: &str, value: &Value) -> Value {
    json!({ "service": "service-1", "set": "environment", "name": name, "to": value })
}

/// Runs the `yq` the unit has; every development shell has it too.
#[test]
fn a_compose_file_keeps_its_comments() {
    let text = "# Mine\nservices:\n  web:\n    image: nginx:1 # pinned\n    environment:\n      \
        A: \"1\"\n      MODE: bad\n";
    let asked = json!([
        setting("MODE", &json!("good: # one")),
        setting("NEW", &json!("08"))
    ]);
    let compose = OnBox::read(text).unwrap();
    let changed = OnBox::edited(text, &proposal(Kind::App, &compose, &asked)).unwrap();
    assert!(
        changed.contains("# Mine") && changed.contains("# pinned"),
        "{changed}"
    );
    let read = OnBox::read(&changed).unwrap();
    let env = &read["services"]["web"]["environment"];
    assert_eq!(
        *env,
        json!({ "A": "1", "MODE": "good: # one", "NEW": "08" })
    );

    let shared = "x: &env\n  MODE: bad\nservices:\n  web:\n    image: a\n    environment: *env\n  \
        two:\n    image: b\n    environment: *env\n";
    let compose = OnBox::read(shared).unwrap();
    let change = json!([setting("MODE", &json!("good"))]);
    assert!(OnBox::edited(shared, &proposal(Kind::App, &compose, &change)).is_err());
}

#[test]
fn a_store_record_is_shown_and_read_back() {
    let row = json!({ "package": "docker.io/library/redis:7", "command": ["redis-server"],
        "values": { "MODE": "bad", "port": 6379, "frontPort": 30001, "transport": "http" } });
    let compose = OnBox::as_compose(&row);
    assert_eq!(
        compose["services"]["service"]["image"],
        "docker.io/library/redis:7"
    );
    let asked = json!([setting("MODE", &json!("good")), { "set": "port", "to": 6380 }]);
    let changed = proposal(Kind::Store, &compose, &asked).over(&compose);
    let values = OnBox::as_values(&row["values"], &changed).unwrap();
    assert_eq!(
        values,
        json!({ "MODE": "good", "port": 6380, "frontPort": 30001, "transport": "http",
            "command": ["redis-server"] })
    );
    let quoted = json!({ "services": { "service": { "environment": { "A": "\"" } } } });
    assert!(OnBox::as_values(&row["values"], &quoted).is_err());
}

#[test]
fn a_start_is_over_only_when_its_file_says_so() {
    let job = |phase: Value| OnBox::store_job(&json!({ "phase": phase }));
    assert_eq!(job(json!("running")), Job::Worked);
    assert_eq!(job(json!("failed")), Job::Failed);
    assert_eq!(
        (job(json!("installing")), job(json!(null))),
        (Job::Busy, Job::Busy)
    );
}

#[test]
fn a_project_s_file_says_where_it_is_from() {
    let compose = json!({ "services": { "web": { "image": "a/b", "command": "x: # y" } } });
    let page = "https://example.org/a\nservices: {}".to_string();
    let file = losos_repair_core::ProjectFile::new(page, compose.clone());
    let text = OnBox::written(&file).unwrap();
    assert!(text.starts_with("# From https://example.org/aservices:{}\n# "));
    assert_eq!(OnBox::read(&text).unwrap(), compose);
}
