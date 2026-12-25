use alloc::string::String;
use alloc::vec;

use super::{Catalogue, GrantBook, Grants, Refusal};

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
    let held: vec::Vec<String> = vec!["admins".into(), "losos-backup".into()];
    let mut shaped = held.clone();
    Grants::default().shape(&mut shaped, "admins");
    assert_eq!(shaped, ["losos-backup"]);
    let admin = Grants {
        admin: true,
        ..Grants::default()
    };
    let mut kept = held.clone();
    admin.shape(&mut kept, "admins");
    assert_eq!(kept, held);
}

#[test]
fn grants_are_kept_by_person_and_none_is_no_line() {
    let mut book = GrantBook::read(b"not json");
    let write = Grants {
        write: true,
        ..Grants::default()
    };
    book.set("ada", write);
    let book_text = serde_json::to_vec(&book).unwrap();
    let mut book = GrantBook::read(&book_text);
    assert_eq!(book.of("ada"), write);
    assert_eq!(book.of("bo"), Grants::default());
    book.set("ada", Grants::default());
    assert_eq!(serde_json::to_string(&book).unwrap(), "{}");
}
