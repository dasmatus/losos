//! The app commands against the fake: records, removal, Compose.

use super::*;
use crate::compose::Edition;
use crate::losos::Losos;

fn record(release: &str, kind: AppKind, front_port: u16) -> Record {
    Record::build()
        .release(release.into())
        .kind(kind)
        .title(None)
        .run_as(RunAs::Notshared)
        .front_port(front_port)
        .app_port(None)
        .phase(Phase::Running)
        .message(None)
        .updated_at(0)
        .done()
}

#[test]
fn a_box_with_apps_turned_off_says_so_and_installs_nothing() {
    let mut f = crate::fake::FakeLosos::default().with_apps(None);
    assert_eq!(
        cmd_apps(&mut f).unwrap(),
        json!({ "available": false, "reason": "off", "apps": [] })
    );
    assert!(cmd_app_compose(&mut f, &ComposeRequest::parse(&compose_body()).unwrap()).is_err());
    assert_eq!(*f.app_jobs(), [] as [(String, Action); 0]);
}

#[test]
fn a_busy_record_whose_job_is_gone_reads_as_failed() {
    let mut f = crate::fake::FakeLosos::default();
    cmd_app_compose(&mut f, &ComposeRequest::parse(&compose_body()).unwrap()).unwrap();
    assert_eq!(cmd_apps(&mut f).unwrap()["apps"][0]["phase"], "installing");
    f.app_jobs_active_mut().clear();
    let apps = cmd_apps(&mut f).unwrap();
    assert_eq!(apps["apps"][0]["phase"], "failed");
    assert!(apps["apps"][0]["message"].is_string());
}

#[test]
fn removing_marks_the_record_and_starts_the_job_even_for_an_old_chart() {
    let mut f = crate::fake::FakeLosos::default();
    f.save_app_record(&record("jellyfin", AppKind::Chart, 30000))
        .unwrap();
    let out = cmd_app_remove(&mut f, "jellyfin").unwrap();
    assert_eq!(out["phase"], "removing");
    assert_eq!(
        f.app_jobs().last(),
        Some(&("jellyfin".to_string(), Action::Remove))
    );
    assert!(
        cmd_app_remove(&mut f, "jellyfin").is_err(),
        "still removing"
    );
    assert!(cmd_app_remove(&mut f, "nothing").is_err());
}

fn compose_body() -> Value {
    json!({
        "release": "board",
        "title": "Board",
        "compose": "services:\n  web:\n    image: board:1\n",
        "files": { "site/index.html": "<h1>hi</h1>", "app.env": "A=1" },
    })
}

#[test]
fn a_compose_app_is_recorded_as_notshared_on_podman_and_its_files_saved() {
    let mut f = crate::fake::FakeLosos::default();
    let req = ComposeRequest::parse(&compose_body()).unwrap();
    let out = cmd_app_compose(&mut f, &req).unwrap();
    assert_eq!(out["kind"], "compose");
    assert_eq!(out["runAs"], "notshared");
    assert_eq!(out["title"], "Board");
    assert_eq!(out["phase"], "installing");
    assert_eq!(out["frontPort"], 30000);
    let saved = f.sources().text(SourceOf::App("board"), Edition::Saved);
    assert!(saved.unwrap().compose().contains("image: board:1"));
    assert_eq!(saved.unwrap().files().len(), 2);
    assert_eq!(*f.app_jobs(), vec![("board".to_string(), Action::Install)]);

    // A change while the job runs waits; after it, it goes through and
    // keeps the port.
    assert!(cmd_app_compose(&mut f, &req).is_err());
    f.app_jobs_active_mut().clear();
    let again = cmd_app_compose(&mut f, &req).unwrap();
    assert_eq!(again["frontPort"], 30000);
}

#[test]
fn a_compose_app_cannot_take_an_old_charts_name_or_a_builtin_one() {
    let mut f = crate::fake::FakeLosos::default();
    f.save_app_record(&record("board", AppKind::Chart, 30000))
        .unwrap();
    let e = cmd_app_compose(&mut f, &ComposeRequest::parse(&compose_body()).unwrap()).unwrap_err();
    assert!(e.to_string().contains("Another app"), "{e}");

    let mut f = crate::fake::FakeLosos::default();
    f.apps_mut()
        .as_mut()
        .unwrap()
        .set_builtin(vec!["board".into()]);
    let e = cmd_app_compose(&mut f, &ComposeRequest::parse(&compose_body()).unwrap()).unwrap_err();
    assert!(e.to_string().contains("box's own apps"), "{e}");
    let e = cmd_app_remove(&mut f, "board").unwrap_err();
    assert!(e.to_string().contains("stays"), "{e}");
}
