use super::{Losos, Sync};
use crate::fake::FakeLosos;
use crate::losos::cmd_apply;
use serde_json::Value;

/// The three steps of a sync, one after the other.
pub(in crate::losos) fn cmd_config_sync(appliance: &mut FakeLosos) -> anyhow::Result<Value> {
    decided(appliance)?.push(appliance).finish(appliance)
}

fn decided(appliance: &mut FakeLosos) -> anyhow::Result<Sync> {
    let repo = appliance.config_repo();
    Sync::decide(appliance, repo.as_ref())
}

#[test]
fn a_box_with_a_push_ahead_says_so_and_is_free_until_it_ends() {
    let mut appliance = FakeLosos::new().with_config_repo();
    let sync = decided(&mut appliance).unwrap();
    assert!(sync.has_a_push());
    assert!(appliance.pushed().is_empty(), "deciding pushes nothing");
    let report = appliance.load_sync_report().unwrap().unwrap();
    assert_eq!(*report.state(), losos_states::State::Waiting);
    assert!(
        report.detail().contains("being copied"),
        "{}",
        report.detail()
    );

    // An Apply in between is neither lost nor in the way.
    cmd_apply(&mut appliance, "{ losos.hostName = \"box2\"; }").unwrap();
    let out = sync.push(&mut appliance).finish(&mut appliance).unwrap();
    assert_eq!(out["sync"]["state"], "ok");
    assert_ne!(out["sync"]["remoteHead"], out["head"]["sha"]);
    let out = cmd_config_sync(&mut appliance).unwrap();
    assert_eq!(out["sync"]["remoteHead"], out["head"]["sha"]);
}

#[test]
fn a_box_in_step_has_nothing_to_push() {
    let mut appliance = FakeLosos::new().with_config_repo();
    cmd_config_sync(&mut appliance).unwrap();
    let sync = decided(&mut appliance).unwrap();
    assert!(!sync.has_a_push());
    let out = sync.push(&mut appliance).finish(&mut appliance).unwrap();
    assert_eq!(out["sync"]["state"], "ok");
    assert_eq!(appliance.pushed().len(), 1);
}
