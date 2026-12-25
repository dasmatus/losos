//! Names, hashes and changes to the people file, with no file about.

use alloc::string::ToString;

use crate::account_name::AccountName;
use crate::document::Document;
use crate::group::Group;
use crate::membership::NewAccount;
use crate::password::Secret;
use crate::password_hash::PasswordHash;
use crate::random::{NoRandom, Random};
use crate::refused::Refused;
use crate::vouch::Vouched;

/// Bytes that count up.
struct Counted;

impl Random for Counted {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandom> {
        for (byte, count) in bytes.iter_mut().zip(1u8..) {
            *byte = count;
        }
        Ok(())
    }
}

/// A source that has run dry.
struct Dry;

impl Random for Dry {
    fn fill(&self, _bytes: &mut [u8]) -> Result<(), NoRandom> {
        Err(NoRandom)
    }
}

fn account<'a>(name: &'a str, groups: &'a [&'a str]) -> NewAccount<'a> {
    NewAccount::build()
        .name(name)
        .display_name(" ")
        .email("")
        .hash("")
        .groups(groups)
        .done()
}

#[test]
fn names_are_lower_case_and_start_with_a_letter() {
    assert!(AccountName::check("matus").is_ok());
    assert!(AccountName::check("a.b-c_9").is_ok());
    for bad in ["", "Matus", "9lives", "two words", "x/y", &"a".repeat(33)] {
        assert!(AccountName::check(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn the_boxs_own_account_names_are_refused() {
    for taken in ["notshared", "shared", "kindashared", "losos", "losos-repos"] {
        let error = AccountName::check(taken).unwrap_err();
        assert!(error.contains("box's own accounts"), "{taken}: {error}");
    }
    assert!(AccountName::check("notshared2").is_ok());
}

#[test]
fn a_hash_is_argon2id_with_authelias_parameters_and_checks_out() {
    let secret = Secret::new("correct horse battery");
    let hash = PasswordHash::make(&secret, &Counted).unwrap();
    assert!(
        hash.starts_with("$argon2id$v=19$m=65536,t=3,p=4$"),
        "{hash}"
    );
    assert!(PasswordHash::matches(&hash, &secret));
    assert!(!PasswordHash::matches(
        &hash,
        &Secret::new("wrong horse battery")
    ));
}

#[test]
fn no_random_bytes_means_no_hash() {
    let error = PasswordHash::make(&Secret::new("x"), &Dry).unwrap_err();
    assert_eq!(error.to_string(), "no random bytes");
}

#[test]
fn a_name_given_up_and_an_account_disabled_end_their_sign_ins() {
    let mut doc = Document::default();
    doc.add(&account("ada", &[Group::Admins.name()])).unwrap();
    doc.add(&account("eva", &[])).unwrap();
    assert!(doc.holding("eva", 0).is_some());
    doc.set_disabled("eva", true, None, 100).unwrap();
    assert!(doc.set_disabled("eva", false, None, 100).unwrap());
    assert!(!doc.set_disabled("eva", false, None, 100).unwrap());
    assert!(doc.holding("eva", 100).is_none());
    assert!(doc.holding("eva", 101).is_some());
    // The clock went back: the later end stands.
    doc.remove("eva", None, 50).unwrap();
    doc.add(&account("eva", &[])).unwrap();
    assert!(doc.holding("eva", 100).is_none());
    assert_eq!(doc.remove("ada", None, 200), Err(Refused::LastAdmin));
}

#[test]
fn an_assertion_makes_an_account_and_an_older_one_changes_nothing() {
    let mut doc = Document::default();
    doc.add(&account("ada", &[Group::Admins.name()])).unwrap();
    let groups = ["losos-mail".to_string(), Group::Locked.name().to_string()];
    let says = |sequence| {
        Vouched::checked("oma", "Oma", "oma@kitchen", &groups, sequence, Some("ada")).unwrap()
    };
    doc.vouch(says(3), &Counted).unwrap();
    assert_eq!(*doc.users()["oma"].groups(), ["losos-mail"]);
    assert_eq!(*doc.users()["oma"].displayname(), "Oma");
    assert!(doc.vouch(says(2), &Counted).is_err());
    assert!(doc.vouch(says(3), &Counted).is_ok());
    let reach = [Group::Admins.name().to_string()];
    assert!(Vouched::checked("oma", "", "oma@kitchen", &reach, 4, None).is_err());
    assert!(Vouched::checked("oma", "", "nowhere", &[], 4, None).is_err());
}
