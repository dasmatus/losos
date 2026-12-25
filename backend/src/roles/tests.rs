use super::*;

fn g(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

#[test]
fn custom_roles_are_saved_renamed_and_forgotten() {
    let dir = assert_fs::TempDir::new().unwrap();
    let presets = Presets::new(dir.path().join("roles.json"));
    let id = presets
        .put(None, "Backup helpers", &g(&["backup", "account", "backup"]))
        .unwrap();
    assert_eq!(id, "backup-helpers");
    assert_eq!(*presets.all()[&id].sections(), g(&["backup", "account"]));
    // The same name twice is refused, whatever its case.
    assert!(presets.put(None, "backup HELPERS", &[]).is_err());
    // A name with no letters still gets an id that is a group's tail.
    let odd = presets.put(None, "42", &[]).unwrap();
    assert_eq!(odd, "role-42");
    assert!(presets.put(None, "Mystery", &g(&["vault"])).is_err());
    presets
        .put(Some(&id), "Backup desk", &g(&["backup"]))
        .unwrap();
    assert_eq!(*presets.all()[&id].name(), "Backup desk");
    presets.remove(&id).unwrap();
    assert!(!presets.all().contains_key(&id));
    assert!(presets.remove(&id).is_err());
}
