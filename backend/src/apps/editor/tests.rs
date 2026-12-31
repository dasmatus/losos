//! Opening, checking and saving an app's Compose file against the fake.

use super::*;
use crate::apps::{cmd_app_compose, ComposeRequest};
use crate::fake::FakeLosos;

fn ask(compose: &str, revision: Option<&str>) -> ComposeRequest {
    let body = json!({
        "release": "board", "title": "Board", "compose": compose, "revision": revision,
        "files": { "app.env": "A=1" },
    });
    ComposeRequest::parse(&body).unwrap()
}

fn text(image: &str) -> String {
    format!("services:\n  web:\n    image: {image}\n    ports: [8080]\n")
}

/// The app's job ended in `phase`.
fn ended(losos: &mut FakeLosos, phase: &str) {
    losos.app_jobs_active_mut().clear();
    let mut record = serde_json::to_value(&losos.app_records()[0]).unwrap();
    record["phase"] = json!(phase);
    losos.app_records_mut()[0] = serde_json::from_value(record).unwrap();
}

#[test]
fn what_the_box_refuses_is_said_before_anything_is_saved() {
    let mut losos = FakeLosos::default();
    let greedy = ask(
        "services:\n  web:\n    image: a\n    privileged: true\n",
        None,
    );
    let checked = AppEditor::new("board").check(&mut losos, greedy.source());
    let verdict = AppEditor::verdict(checked).unwrap();
    assert!(verdict["problem"].as_str().unwrap().contains("privileged"));
    let refused = cmd_app_compose(&mut losos, &greedy).unwrap_err();
    assert!(refused.downcast_ref::<Invalid>().is_some(), "{refused}");
    assert!(losos.app_records().is_empty() && losos.app_jobs().is_empty());

    let fine = ask(&text("a:1"), None);
    let checked = AppEditor::new("board").check(&mut losos, fine.source());
    assert_eq!(
        AppEditor::verdict(checked).unwrap(),
        json!({ "problem": null, "port": 8080 })
    );
    assert_eq!(losos.app_records().as_slice(), []);
}

#[test]
fn a_save_over_someone_elses_change_is_refused() {
    let mut losos = FakeLosos::default();
    cmd_app_compose(&mut losos, &ask(&text("a:1"), None)).unwrap();
    ended(&mut losos, "running");
    let opened = AppEditor::new("board").open(&mut losos).unwrap();
    assert_eq!(opened["files"]["app.env"], "A=1");
    let revision = opened["revision"].as_str().unwrap().to_string();
    cmd_app_compose(&mut losos, &ask(&text("a:2"), Some(&revision))).unwrap();
    ended(&mut losos, "running");
    let late = cmd_app_compose(&mut losos, &ask(&text("a:3"), Some(&revision))).unwrap_err();
    assert!(late.downcast_ref::<Conflict>().is_some(), "{late}");
    let opened = AppEditor::new("board").open(&mut losos).unwrap();
    assert_eq!(opened["compose"], text("a:2"));
}

#[test]
fn the_last_text_that_ran_is_kept_until_another_one_does() {
    let mut losos = FakeLosos::default();
    let mut save = |image: &str, phase: &str| {
        cmd_app_compose(&mut losos, &ask(&text(image), None)).unwrap();
        ended(&mut losos, phase);
        let opened = AppEditor::new("board").open(&mut losos).unwrap();
        opened["worked"]["compose"].as_str().map(str::to_string)
    };
    assert_eq!(save("a:1", "running"), None);
    assert_eq!(save("a:2", "failed"), Some(text("a:1")));
    assert_eq!(save("a:3", "failed"), Some(text("a:1")));
    assert_eq!(save("a:4", "running"), None);
    assert_eq!(save("a:5", "failed"), Some(text("a:4")));
}

#[test]
fn there_is_nothing_to_open_for_a_name_no_app_has() {
    let mut losos = FakeLosos::default();
    assert!(AppEditor::new("board").open(&mut losos).is_err());
    assert!(AppEditor::new("../x").open(&mut losos).is_err());
}

#[test]
fn a_new_app_never_takes_the_place_of_one_of_its_name() {
    let mut losos = FakeLosos::default();
    cmd_app_compose(&mut losos, &ask(&text("a:1"), Some("new"))).unwrap();
    ended(&mut losos, "running");
    let twice = cmd_app_compose(&mut losos, &ask(&text("a:2"), Some("new"))).unwrap_err();
    assert!(twice.downcast_ref::<Conflict>().is_some(), "{twice}");
}

#[test]
fn an_app_from_a_chart_has_no_compose_file_to_open() {
    let mut losos = FakeLosos::default();
    cmd_app_compose(&mut losos, &ask(&text("a:1"), None)).unwrap();
    let mut record = serde_json::to_value(&losos.app_records()[0]).unwrap();
    record["kind"] = json!("chart");
    losos.app_records_mut()[0] = serde_json::from_value(record).unwrap();
    let refused = AppEditor::new("board").open(&mut losos).unwrap_err();
    assert!(refused.downcast_ref::<Conflict>().is_some(), "{refused}");
}
