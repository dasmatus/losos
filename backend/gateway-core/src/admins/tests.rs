use super::Admins;
use crate::counted::Counted;
use crate::refusal::Refusal;

struct Office;

impl Office {
    fn password() -> &'static str {
        "Correct-horse-42"
    }

    fn with_eva() -> Admins {
        let mut admins = Admins::default();
        let hash = Admins::hash(Self::password(), &Counted::default()).unwrap();
        admins.add("eva", hash, "manage key", 1_000).unwrap();
        admins
    }
}

#[test]
fn a_password_opens_only_for_the_admin_it_belongs_to() {
    let admins = Office::with_eva();
    assert!(Admins::matches(admins.hash_of("eva"), Office::password()));
    assert!(!Admins::matches(admins.hash_of("eva"), "Correct-horse-43"));
    assert!(!Admins::matches(admins.hash_of("adam"), Office::password()));
}

#[test]
fn a_name_is_taken_once_and_a_weak_password_is_refused() {
    let mut admins = Office::with_eva();
    let again = admins.add("eva", "hash".into(), "eva", 2_000);
    assert!(matches!(again, Err(Refusal::Rule(_))));
    let shouted = admins.add("Eva", "hash".into(), "eva", 2_000);
    assert!(matches!(shouted, Err(Refusal::Rule(_))));
    let weak = Admins::hash("password", &Counted::default());
    assert!(matches!(weak, Err(Refusal::Rule(_))));
}

#[test]
fn the_list_for_the_page_has_no_secret() {
    let rows = Office::with_eva().rows();
    let text = serde_json::to_string(&rows).unwrap();
    assert_eq!(
        text,
        r#"[{"name":"eva","secondFactor":false,"addedAt":1000,"addedBy":"manage key","box":null}]"#
    );
}

#[test]
fn what_is_kept_reads_back_the_same() {
    let admins = Office::with_eva();
    let text = serde_json::to_string(&admins).unwrap();
    assert_eq!(serde_json::from_str::<Admins>(&text).unwrap(), admins);
}

#[test]
fn only_an_admin_who_is_there_can_be_removed_or_renewed() {
    let mut admins = Office::with_eva();
    let gone = Refusal::Unknown("adam".into());
    assert_eq!(admins.remove("adam"), Err(gone.clone()));
    assert_eq!(admins.renew("adam", "hash".into(), true), Err(gone));
    admins.remove("eva").unwrap();
    assert!(admins.is_empty());
}
