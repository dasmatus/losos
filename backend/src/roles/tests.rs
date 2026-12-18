use super::*;

fn g(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

#[test]
fn the_role_is_read_off_the_groups() {
    assert_eq!(role_of(&g(&[OWNER, ADMINS])).role, Role::Owner);
    assert_eq!(role_of(&g(&[ADMINS])).role, Role::Admin);
    assert_eq!(
        role_of(&g(&[MODERATORS, "losos-backup"])).role,
        Role::Moderator
    );
    assert_eq!(role_of(&g(&["losos-backup"])).role, Role::Member);
    assert_eq!(role_of(&g(&[])).role, Role::Member);
    assert_eq!(role_of(&g(&[GUESTS, "losos-account"])).role, Role::Guest);
    let custom = role_of(&g(&["losos-role-helpers", "losos-backup"]));
    assert_eq!(custom.role, Role::Member);
    assert_eq!(custom.custom.as_deref(), Some("helpers"));
    // A custom role with the moderation section moderates.
    let mods = role_of(&g(&["losos-role-desk", MODERATORS]));
    assert_eq!(mods.role, Role::Moderator);
    assert_eq!(mods.custom.as_deref(), Some("desk"));
}

#[test]
fn moderators_act_on_members_and_guests_only() {
    assert!(may_moderate(Role::Moderator, Role::Member));
    assert!(may_moderate(Role::Moderator, Role::Guest));
    assert!(!may_moderate(Role::Moderator, Role::Moderator));
    assert!(!may_moderate(Role::Moderator, Role::Admin));
    assert!(may_moderate(Role::Admin, Role::Admin));
    assert!(!may_moderate(Role::Admin, Role::Owner));
    assert!(!may_moderate(Role::Member, Role::Guest));
}

#[test]
fn a_role_bundle_replaces_what_came_with_it() {
    let none = BTreeMap::new();
    assert_eq!(
        normalize(&g(&[ADMINS, GUESTS]), &none).unwrap(),
        g(&[ADMINS])
    );
    assert_eq!(
        normalize(&g(&[GUESTS, "losos-backup"]), &none).unwrap(),
        g(&[GUESTS, "losos-account"])
    );
    assert_eq!(
        normalize(&g(&[MODERATORS, "losos-account"]), &none).unwrap(),
        g(&[MODERATORS, "losos-account"])
    );
    assert!(normalize(&g(&["losos-role-ghost"]), &none).is_err());
    let mut presets = BTreeMap::new();
    presets.insert(
        "helpers".to_string(),
        Preset {
            name: "Helpers".into(),
            sections: g(&["backup", "account"]),
        },
    );
    assert_eq!(
        normalize(&g(&["losos-role-helpers", "losos-storage"]), &presets).unwrap(),
        g(&["losos-role-helpers", "losos-backup", "losos-account"])
    );
}

#[test]
fn custom_roles_are_saved_renamed_and_forgotten() {
    let dir = assert_fs::TempDir::new().unwrap();
    let presets = Presets::new(dir.path().join("roles.json"));
    let id = presets
        .put(None, "Backup helpers", &g(&["backup", "account", "backup"]))
        .unwrap();
    assert_eq!(id, "backup-helpers");
    assert_eq!(presets.all()[&id].sections, g(&["backup", "account"]));
    // The same name twice is refused, whatever its case.
    assert!(presets.put(None, "backup HELPERS", &[]).is_err());
    // A name with no letters still gets an id that is a group's tail.
    let odd = presets.put(None, "42", &[]).unwrap();
    assert_eq!(odd, "role-42");
    assert!(presets.put(None, "Mystery", &g(&["vault"])).is_err());
    presets
        .put(Some(&id), "Backup desk", &g(&["backup"]))
        .unwrap();
    assert_eq!(presets.all()[&id].name, "Backup desk");
    presets.remove(&id).unwrap();
    assert!(!presets.all().contains_key(&id));
    assert!(presets.remove(&id).is_err());
}
