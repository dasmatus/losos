//! The credentials of a computer's backups.

use super::{cloud_box, person};
use losos_ctl::fake::FakeLosos;
use losos_ctl::losos::cmd_device_backups;
use losos_ctl::people::OWNER;
use losos_ctl::setup::NotReady;

#[test]
fn backups_on_a_box_without_losos_repos_get_the_cloud_alone() {
    let mut f = cloud_box();
    let out = cmd_device_backups(&mut f, &person("matus", &[OWNER]), "laptop").unwrap();
    assert_eq!(out["cloud"]["user"], "notshared");
    assert!(out["repos"].is_null());
    assert_eq!(out["reposOff"], true);
}

#[test]
fn backups_with_neither_app_up_are_not_now() {
    let mut f = FakeLosos::new().with_config_repo();
    f.state_mut().set_claimed(true);
    let err = cmd_device_backups(&mut f, &person("matus", &[OWNER]), "laptop").unwrap_err();
    assert!(err.downcast_ref::<NotReady>().is_some(), "{err:#}");
    let err = cmd_device_backups(&mut f, &person("matus", &[OWNER]), "../x").unwrap_err();
    assert!(err.downcast_ref::<NotReady>().is_none(), "{err:#}");
}
