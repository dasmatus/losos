//! Roles read off the groups, and the groups a role gives.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::group::Group;
use crate::role::{Role, Standing};
use crate::role_groups::Preset;

fn groups(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

#[test]
fn the_role_is_read_off_the_groups() {
    assert_eq!(
        Standing::of(&groups(&[Group::Owner.name(), Group::Admins.name()])).role,
        Role::Owner
    );
    assert_eq!(
        Standing::of(&groups(&[Group::Admins.name()])).role,
        Role::Admin
    );
    assert_eq!(
        Standing::of(&groups(&[Group::Moderators.name(), "losos-backup"])).role,
        Role::Moderator
    );
    assert_eq!(Standing::of(&groups(&["losos-backup"])).role, Role::Member);
    assert_eq!(Standing::of(&groups(&[])).role, Role::Member);
    assert_eq!(
        Standing::of(&groups(&[Group::Guests.name(), "losos-account"])).role,
        Role::Guest
    );
    let custom = Standing::of(&groups(&["losos-role-helpers", "losos-backup"]));
    assert_eq!(custom.role, Role::Member);
    assert_eq!(custom.custom.as_deref(), Some("helpers"));
    // A custom role with the moderation section moderates.
    let mods = Standing::of(&groups(&["losos-role-desk", Group::Moderators.name()]));
    assert_eq!(mods.role, Role::Moderator);
    assert_eq!(mods.custom.as_deref(), Some("desk"));
}

#[test]
fn moderators_act_on_members_and_guests_only() {
    assert!(Role::Moderator.may_moderate(Role::Member));
    assert!(Role::Moderator.may_moderate(Role::Guest));
    assert!(!Role::Moderator.may_moderate(Role::Moderator));
    assert!(!Role::Moderator.may_moderate(Role::Admin));
    assert!(Role::Admin.may_moderate(Role::Admin));
    assert!(!Role::Admin.may_moderate(Role::Owner));
    assert!(!Role::Member.may_moderate(Role::Guest));
}

#[test]
fn a_role_bundle_replaces_what_came_with_it() {
    let none = BTreeMap::new();
    assert_eq!(
        Preset::normalize(
            &groups(&[Group::Admins.name(), Group::Guests.name()]),
            &none
        )
        .unwrap(),
        groups(&[Group::Admins.name()])
    );
    assert_eq!(
        Preset::normalize(&groups(&[Group::Guests.name(), "losos-backup"]), &none).unwrap(),
        groups(&[Group::Guests.name(), "losos-account"])
    );
    assert_eq!(
        Preset::normalize(&groups(&[Group::Moderators.name(), "losos-account"]), &none).unwrap(),
        groups(&[Group::Moderators.name(), "losos-account"])
    );
    assert!(Preset::normalize(&groups(&["losos-role-ghost"]), &none).is_err());
    let mut presets = BTreeMap::new();
    presets.insert(
        "helpers".to_string(),
        Preset {
            name: "Helpers".into(),
            sections: groups(&["backup", "account"]),
        },
    );
    assert_eq!(
        Preset::normalize(&groups(&["losos-role-helpers", "losos-storage"]), &presets).unwrap(),
        groups(&["losos-role-helpers", "losos-backup", "losos-account"])
    );
}
