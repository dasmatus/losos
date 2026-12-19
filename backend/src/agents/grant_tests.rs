use super::{Catalogue, GrantFile, Grants, Refusal};
use crate::people::{Person, ADMINS};

fn check(grants: Grants, tool: &str, confirm: Option<&str>) -> Result<(), Refusal> {
    let catalogue = Catalogue::bare();
    grants.check(catalogue.named(tool), confirm)
}

#[test]
fn with_nothing_granted_an_ai_tool_only_reads() {
    let none = Grants::default();
    assert_eq!(check(none, "mail_read", None), Ok(()));
    assert_eq!(check(none, "look_update", None), Err(Refusal::ReadOnly));
    assert_eq!(
        check(none, "mail_send", Some("mail_send")),
        Err(Refusal::ReadOnly)
    );
    assert_eq!(check(none, "sdsmm_chats", None), Err(Refusal::Secure));
    assert_eq!(none.check(None, None), Err(Refusal::NotATool));
}

#[test]
fn a_destructive_call_is_confirmed_by_its_own_name() {
    let write = Grants {
        write: true,
        ..Grants::default()
    };
    assert_eq!(check(write, "look_update", None), Ok(()));
    let unconfirmed = Err(Refusal::Unconfirmed("mail_send".into()));
    assert_eq!(check(write, "mail_send", None), unconfirmed);
    assert_eq!(
        check(write, "mail_send", Some("factory_reset")),
        unconfirmed
    );
    assert_eq!(check(write, "mail_send", Some("mail_send")), Ok(()));
}

#[test]
fn secure_messaging_opens_on_its_own_grant() {
    let secure = Grants {
        secure: true,
        ..Grants::default()
    };
    assert_eq!(check(secure, "sdsmm_chats", None), Ok(()));
    assert_eq!(
        check(secure, "sdsmm_send", Some("sdsmm_send")),
        Err(Refusal::ReadOnly)
    );
}

#[test]
fn an_administrator_acts_as_one_only_when_granted() {
    let ada = Person {
        name: "ada".into(),
        display_name: "Ada".into(),
        groups: vec![ADMINS.into(), "losos-backup".into()],
    };
    let shaped = Grants::default().shape(ada.clone());
    assert!(!shaped.is_admin());
    assert_eq!(shaped.groups, ["losos-backup"]);
    let admin = Grants {
        admin: true,
        ..Grants::default()
    };
    assert!(admin.shape(ada).is_admin());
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
