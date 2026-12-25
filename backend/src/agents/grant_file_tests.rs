use super::{GrantFile, Grants};
use crate::people::{Person, ADMINS};

#[test]
fn an_administrator_acts_as_one_only_when_the_file_grants_it() {
    let dir = assert_fs::TempDir::new().unwrap();
    let file = GrantFile::at(dir.path());
    let ada = Person {
        name: "ada".into(),
        display_name: "Ada".into(),
        groups: vec![ADMINS.into(), "losos-backup".into()],
    };
    let shaped = file.shape(ada.clone());
    assert!(!shaped.is_admin());
    assert_eq!(shaped.groups, ["losos-backup"]);
    let admin = Grants {
        admin: true,
        ..Grants::default()
    };
    file.set("ada", admin).unwrap();
    assert!(file.shape(ada).is_admin());
}

#[test]
fn grants_are_kept_by_person_and_none_is_no_line() {
    let dir = assert_fs::TempDir::new().unwrap();
    let file = GrantFile::at(dir.path());
    assert_eq!(file.of("ada"), Grants::default());
    let write = Grants {
        write: true,
        ..Grants::default()
    };
    file.set("ada", write).unwrap();
    assert_eq!(file.of("ada"), write);
    assert_eq!(file.of("bo"), Grants::default());
    file.set("ada", Grants::default()).unwrap();
    let kept = std::fs::read_to_string(dir.path().join("agent-grants.json")).unwrap();
    assert_eq!(kept.trim(), "{}");
}
