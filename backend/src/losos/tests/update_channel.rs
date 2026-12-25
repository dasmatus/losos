use super::*;
use losos_state_core::model::Rebuild;

#[test]
fn update_is_off_without_an_upstream_and_reports_it() {
    let mut f = FakeLosos::new();
    let commits = f.commits().len();
    let out = cmd_config_update(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "off");
    assert!(out["upstream"]["url"].is_null());
    assert_eq!(f.commits().len(), commits);
    // And a box that follows but never looked says so.
    let out = cmd_config(&mut following()).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "pending");
    assert_eq!(out["upstream"]["branch"], "main");
}

#[test]
fn update_now_takes_a_new_published_commit_and_builds_it() {
    let mut f = following();
    f.set_upstream_head(Some("a".repeat(40)));
    let out = cmd_config_update_now(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "ok");
    let detail = out["upstream"]["report"]["detail"].as_str().unwrap();
    assert!(detail.contains("building it now"), "{detail}");
    assert!(out["job"].is_string(), "{out}");
    assert!(f.spawned());
    assert_eq!(
        f.state().rebuild().as_ref().map(Rebuild::state),
        Some(RebuildState::Building)
    );
}

#[test]
fn update_now_queues_nothing_when_up_to_date_or_not_following() {
    let mut f = following();
    f.set_upstream_head(Some("a".repeat(40)));
    cmd_config_update(&mut f).unwrap();
    f.set_spawned(false);
    let out = cmd_config_update_now(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "ok");
    assert!(out["job"].is_null(), "{out}");
    assert!(!f.spawned());

    let mut f = FakeLosos::new();
    let out = cmd_config_update_now(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "off");
    assert!(out["job"].is_null());
    assert!(!f.spawned());
}

#[test]
fn update_now_waits_for_a_running_rebuild_and_refuses_during_an_erase() {
    let mut f = following();
    f.set_upstream_head(Some("a".repeat(40)));
    f.state_mut()
        .set_rebuild(Some(building("job-9", MSG_STARTED)));
    let out = cmd_config_update_now(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "waiting");
    assert!(out["job"].is_null());
    assert!(!f.spawned());

    let mut f = following();
    f.set_upstream_head(Some("a".repeat(40)));
    f.state_mut().set_erase(Some(
        losos_state_core::erase::Erase::build()
            .phase(crate::erase::Phase::Waiting)
            .backup(false)
            .started_at(0)
            .deadline(None)
            .job(None)
            .message(String::new())
            .outside(crate::erase::Outside::default())
            .done(),
    ));
    assert!(cmd_config_update_now(&mut f).is_err());
    assert!(!f.spawned());
}

#[test]
fn update_takes_a_new_published_commit_once_and_queues_no_rebuild() {
    let mut f = following();
    f.set_upstream_head(Some("a".repeat(40)));
    let out = cmd_config_update(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "ok");
    assert_eq!(out["upstream"]["report"]["remoteHead"], "a".repeat(40));
    let last = f.commits().last().unwrap();
    assert_eq!(*last.subject(), "Update to dasmatus/losos main aaaaaaaaaa");
    assert!(last.body().ends_with(&"a".repeat(40)), "{}", last.body());
    // The nightly rebuild takes it; the update itself starts nothing.
    assert!(!f.spawned());

    // Nothing new: nothing committed.
    let commits = f.commits().len();
    let out = cmd_config_update(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "ok");
    assert_eq!(f.commits().len(), commits);

    f.set_upstream_head(Some("b".repeat(40)));
    cmd_config_update(&mut f).unwrap();
    assert_eq!(f.commits().len(), commits + 1);
    assert_eq!(
        *f.upstream_mark().as_ref().unwrap().upstream(),
        "b".repeat(40)
    );
}

#[test]
fn update_holds_on_a_slower_channel_until_it_passes_the_box() {
    let mut f = following();
    let daily = "d".repeat(40);
    let weekly = "w".repeat(40);
    let later = "e".repeat(40);
    f.upstream_bases_mut().insert(daily.clone(), 1_761_600_000); // 2025-10-27
    f.upstream_bases_mut().insert(weekly.clone(), 1_761_000_000); // 2025-10-20
    f.upstream_bases_mut().insert(later.clone(), 1_762_200_000); // 2025-11-03
    f.set_upstream_head(Some(daily.clone()));
    cmd_config_update(&mut f).unwrap();
    let commits = f.commits().len();

    // The owner picks weekly; its last cut is older than what the box runs.
    f.set_upstream_head(Some(weekly));
    let out = cmd_config_update(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "holding");
    let detail = out["upstream"]["report"]["detail"].as_str().unwrap();
    assert!(
        detail.contains("2025-10-20") && detail.contains("2025-10-27"),
        "{detail}"
    );
    assert_eq!(f.commits().len(), commits);
    assert_eq!(*f.upstream_mark().as_ref().unwrap().upstream(), daily);

    // The next weekly cut is newer: the box moves.
    f.set_upstream_head(Some(later.clone()));
    let out = cmd_config_update(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "ok");
    assert_eq!(f.commits().len(), commits + 1);
    assert_eq!(*f.upstream_mark().as_ref().unwrap().upstream(), later);
}
