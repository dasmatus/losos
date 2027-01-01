//! Taking over the gateway's people.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use crate::document::{Document, TakenOver};
use crate::group::Group;
use crate::membership::NewAccount;
use crate::refused::Refused;
use crate::shared::{SharedPeople, SharedPerson};
use crate::shared_take::{Local, Taken};

/// A box where every password was set at `at`, and a moderator suspended
/// `held`.
struct Here {
    at: u64,
    held: &'static str,
}

impl Local for Here {
    fn password_at(&self, _name: &str) -> u64 {
        self.at
    }

    fn suspended(&self, name: &str) -> bool {
        name == self.held
    }

    fn address(&self, name: &str) -> String {
        alloc::format!("{name}@box.test")
    }
}

fn quiet() -> Here {
    Here { at: 0, held: "" }
}

fn person(groups: &[&str], password: &str, at: u64) -> SharedPerson {
    SharedPerson::build()
        .display_name("Eva K".to_string())
        .groups(groups.iter().map(ToString::to_string).collect())
        .password(password.to_string())
        .password_at(at)
        .suspended(false)
        .factors_reset(0)
        .done()
}

fn set(people: &[(&str, SharedPerson)]) -> SharedPeople {
    let mut set = SharedPeople::default();
    for (name, person) in people {
        set.people_mut().insert(name.to_string(), person.clone());
    }
    set
}

fn owned() -> Document {
    let mut doc = Document::default();
    add(
        &mut doc,
        "matus",
        &[Group::Admins.name(), Group::Owner.name()],
    );
    doc
}

fn add(doc: &mut Document, name: &str, groups: &[&str]) {
    let new = NewAccount::build()
        .name(name)
        .display_name("")
        .email("")
        .hash("local")
        .groups(groups)
        .done();
    doc.add(&new).unwrap();
}

fn take(doc: &mut Document, set: &SharedPeople, local: &Here) -> Taken {
    let from = TakenOver::new("https://gw".to_string(), set.digest(), Vec::new());
    doc.take_shared(from, set, local, 100).unwrap()
}

#[test]
fn a_person_of_the_gateway_gets_an_account_here() {
    let mut doc = owned();
    let set = set(&[("eva", person(&["losos-apps", "losos-owner"], "hash", 5))]);
    let taken = take(&mut doc, &set, &quiet());
    assert_eq!(taken.passwords(), &vec![("eva".to_string(), 5)]);
    let eva = &doc.users()["eva"];
    assert_eq!(eva.displayname(), "Eva K");
    assert_eq!(eva.email(), "eva@box.test");
    assert_eq!(*eva.groups(), vec!["losos-apps".to_string()]);
    assert_eq!(doc.shared().as_ref().unwrap().digest(), &set.digest());
}

#[test]
fn the_owner_of_the_box_is_left_alone() {
    let mut doc = owned();
    let mut taken_away = person(&["losos-guests"], "hash", 5);
    taken_away.set_suspended(true);
    let set = set(&[("matus", taken_away)]);
    assert_eq!(take(&mut doc, &set, &quiet()), Taken::default());
    let owner = &doc.users()["matus"];
    assert_eq!(owner.password(), "local");
    assert!(owner.is_in(Group::Admins) && !owner.disabled());
    take(&mut doc, &SharedPeople::default(), &quiet());
    assert!(doc.has_admin());
}

#[test]
fn only_accounts_of_the_gateway_go_with_it() {
    let mut doc = owned();
    add(&mut doc, "mina", &[]);
    take(&mut doc, &set(&[("eva", person(&[], "hash", 5))]), &quiet());
    let taken = take(&mut doc, &SharedPeople::default(), &quiet());
    assert_eq!(*taken.removed(), vec!["eva".to_string()]);
    let left: Vec<&String> = doc.users().keys().collect();
    assert_eq!(left, ["matus", "mina"]);
}

#[test]
fn a_newer_password_of_this_box_stays() {
    let mut doc = owned();
    add(&mut doc, "eva", &[]);
    let set = set(&[("eva", person(&[], "hash", 5))]);
    let later = Here { at: 9, held: "" };
    assert_eq!(take(&mut doc, &set, &later).passwords().as_slice(), []);
    assert_eq!(doc.users()["eva"].password(), "local");
    take(&mut doc, &set, &quiet());
    assert_eq!(doc.users()["eva"].password(), "hash");
}

#[test]
fn both_the_gateway_and_a_moderator_can_keep_someone_out() {
    let mut doc = owned();
    let mut eva = person(&[], "hash", 5);
    eva.set_suspended(true);
    take(&mut doc, &set(&[("eva", eva.clone())]), &quiet());
    assert!(doc.users()["eva"].disabled());
    let refused = doc.set_disabled("eva", false, None, 101).unwrap_err();
    assert_eq!(refused, Refused::ByGateway("eva".to_string()));

    eva.set_suspended(false);
    let held = Here { at: 0, held: "eva" };
    take(&mut doc, &set(&[("eva", eva.clone())]), &held);
    assert!(doc.users()["eva"].disabled());
    take(&mut doc, &set(&[("eva", eva)]), &quiet());
    assert!(!doc.users()["eva"].disabled());
}

#[test]
fn second_factors_go_once_for_each_reset() {
    let mut doc = owned();
    let mut eva = person(&[], "hash", 5);
    eva.set_factors_reset(50);
    let set = set(&[("eva", eva)]);
    assert_eq!(
        *take(&mut doc, &set, &quiet()).factors(),
        vec!["eva".to_string()]
    );
    assert_eq!(
        take(&mut doc, &set, &quiet()).factors().as_slice(),
        [] as [String; 0]
    );
}

#[test]
fn after_leaving_the_accounts_belong_to_the_box() {
    let mut doc = owned();
    take(&mut doc, &set(&[("eva", person(&[], "hash", 5))]), &quiet());
    assert!(!doc.release_unless("https://gw"));
    assert!(doc.release_unless(""));
    assert!(doc.shared().is_none());
    take(&mut doc, &SharedPeople::default(), &quiet());
    assert!(doc.users().contains_key("eva"));
}
