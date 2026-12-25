//! A remote that does not answer.

use super::appliance;
use assert_fs::TempDir;
use losos_ctl::config_repo::NotUp;
use losos_ctl::config_repo::SyncReport;
use losos_ctl::losos::Losos;
use losos_states::State;

#[test]
fn a_published_branch_that_cannot_be_fetched_is_not_up() {
    let dir = TempDir::new().unwrap();
    let (mut l, _) = appliance(&dir);
    let up = losos_ctl::config_repo::Upstream::new(
        format!("file://{}", dir.path().join("absent.git").display()),
        "main".into(),
    );
    let err = l.upstream_fetch(&up).unwrap_err();
    assert!(err.downcast_ref::<NotUp>().is_some(), "{err:#}");
    assert_eq!(l.load_upstream_report().unwrap(), None);
    let report = SyncReport::new(State::Unavailable, "no network", "2026-01-02T03:04:05Z");
    l.save_upstream_report(&report).unwrap();
    assert_eq!(l.load_upstream_report().unwrap(), Some(report));
}
