use alloc::vec::Vec;

use crate::admins::Admins;
use crate::refusal::Refusal;

struct Office;

impl Office {
    fn with_two() -> Admins {
        let mut admins = Admins::default();
        admins.add("eva", "hash".into(), "setup", 1).unwrap();
        admins.add("adam", "hash".into(), "eva", 1).unwrap();
        admins
    }
}

#[test]
fn a_linked_account_is_its_admin_on_that_box_with_that_secret_only() {
    let mut admins = Office::with_two();
    admins.link("eva", "attic", "evka", "secret\n").unwrap();
    assert_eq!(admins.at_home("attic", "evka", "secret"), Some("eva"));
    assert_eq!(admins.at_home("attic", "eva", "secret"), None);
    assert_eq!(admins.at_home("cellar", "evka", "secret"), None);
    assert_eq!(admins.at_home("attic", "evka", "another"), None);
    assert_eq!(admins.homes(), ["attic"]);
    admins.unlink("eva").unwrap();
    assert_eq!(admins.homes(), Vec::<&str>::new());
}

#[test]
fn one_account_is_one_admin() {
    let mut admins = Office::with_two();
    admins.link("eva", "attic", "evka", "secret").unwrap();
    admins.link("eva", "attic", "evka", "secret").unwrap();
    let taken = admins.link("adam", "attic", "evka", "secret");
    assert!(matches!(taken, Err(Refusal::Rule(_))));
    let nobody = admins.link("ida", "attic", "ida", "secret");
    assert!(matches!(nobody, Err(Refusal::Unknown(_))));
}

#[test]
fn a_lost_phone_ends_the_link_and_a_new_password_does_not() {
    let mut admins = Office::with_two();
    admins.link("eva", "attic", "evka", "secret").unwrap();
    admins.renew("eva", "new".into(), false).unwrap();
    assert_eq!(admins.homes(), ["attic"]);
    admins.renew("eva", "new".into(), true).unwrap();
    assert_eq!(admins.homes(), Vec::<&str>::new());
}
