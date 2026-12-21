//! The app commands against the fake: records, ports, removal, Compose.

use super::*;
use crate::losos::Losos;

fn record(release: &str, kind: AppKind, front_port: u16) -> Record {
    Record {
        release: release.into(),
        kind,
        title: None,
        run_as: RunAs::Notshared,
        front_port,
        app_port: None,
        phase: Phase::Running,
        message: None,
        updated_at: 0,
    }
}

#[test]
fn release_names_are_dns_labels() {
    assert!(validate_release("jellyfin").is_ok());
    assert!(validate_release("my-app-2").is_ok());
    for bad in [
        "",
        "2app",
        "App",
        "app-",
        "a_b",
        &"a".repeat(MAX_RELEASE_CHARS + 1),
    ] {
        assert!(validate_release(bad).is_err(), "{bad}");
    }
}

#[test]
fn front_ports_are_kept_on_update_and_allocated_lowest_first() {
    let records = vec![
        record("a", AppKind::Compose, 30000),
        record("b", AppKind::Compose, 30002),
    ];
    assert_eq!(allocate_port((30000, 30002), &records, "b"), Some(30002));
    assert_eq!(allocate_port((30000, 30002), &records, "c"), Some(30001));
    let full = vec![
        record("a", AppKind::Compose, 30000),
        record("b", AppKind::Compose, 30001),
    ];
    assert_eq!(allocate_port((30000, 30001), &full, "c"), None);
    assert_eq!(parse_port_range("30000-30099"), Some((30000, 30099)));
    assert_eq!(parse_port_range("80-90"), None);
}

#[test]
fn a_box_with_apps_turned_off_says_so_and_installs_nothing() {
    let mut f = crate::fake::FakeLosos {
        apps: None,
        ..Default::default()
    };
    assert_eq!(
        cmd_apps(&mut f).unwrap(),
        json!({ "available": false, "reason": "off", "apps": [] })
    );
    assert!(cmd_app_compose(&mut f, &ComposeRequest::parse(&compose_body()).unwrap()).is_err());
    assert_eq!(f.app_jobs, [] as [(String, Action); 0]);
}

#[test]
fn a_busy_record_whose_job_is_gone_reads_as_failed() {
    let mut f = crate::fake::FakeLosos::default();
    cmd_app_compose(&mut f, &ComposeRequest::parse(&compose_body()).unwrap()).unwrap();
    assert_eq!(cmd_apps(&mut f).unwrap()["apps"][0]["phase"], "installing");
    f.app_jobs_active.clear();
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
        f.app_jobs.last(),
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
    let (compose, files) = &f.app_sources["board"];
    assert!(compose.contains("image: board:1"));
    assert_eq!(files.len(), 2);
    assert_eq!(f.app_jobs, vec![("board".to_string(), Action::Install)]);

    // A change while the job runs waits; after it, it goes through and
    // keeps the port.
    assert!(cmd_app_compose(&mut f, &req).is_err());
    f.app_jobs_active.clear();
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
    f.apps.as_mut().unwrap().builtin = vec!["board".into()];
    let e = cmd_app_compose(&mut f, &ComposeRequest::parse(&compose_body()).unwrap()).unwrap_err();
    assert!(e.to_string().contains("box's own apps"), "{e}");
    let e = cmd_app_remove(&mut f, "board").unwrap_err();
    assert!(e.to_string().contains("stays"), "{e}");
}

#[test]
fn a_compose_request_refuses_what_it_cannot_write() {
    for (patch, why) in [
        (json!({ "compose": "" }), "empty"),
        (json!({ "compose": 3 }), "as text"),
        (
            json!({ "files": { "../x": "a" } }),
            "not one the box accepts",
        ),
        (
            json!({ "files": { "/etc/x": "a" } }),
            "not one the box accepts",
        ),
        (
            json!({ "files": { "a": "x", "a/b": "y" } }),
            "both a file and a folder",
        ),
        (json!({ "files": { "a": 1 } }), "must be text"),
        (json!({ "title": "a\nb" }), "one line"),
        (json!({ "release": "Board" }), ""),
    ] {
        let mut body = compose_body();
        for (k, v) in patch.as_object().unwrap() {
            body[k] = v.clone();
        }
        let e = ComposeRequest::parse(&body).unwrap_err();
        assert!(e.to_string().contains(why), "{why}: {e}");
    }
    let mut body = compose_body();
    body["compose"] = json!({ "services": { "web": { "image": "x" } } });
    assert!(ComposeRequest::parse(&body)
        .unwrap()
        .compose
        .contains("\"image\":\"x\""));
}
