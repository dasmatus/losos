use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use super::{NewPerson, Roster};
use crate::refusal::Refusal;

struct Office;

impl Office {
    fn sections() -> BTreeSet<String> {
        ["apps", "account", "moderation"]
            .map(ToString::to_string)
            .into()
    }

    fn list(groups: &[&str]) -> Vec<String> {
        groups.iter().map(ToString::to_string).collect()
    }

    fn add(roster: &mut Roster, name: &str, groups: &[&str]) -> Result<(), Refusal> {
        let groups = Self::list(groups);
        let new = NewPerson::build()
            .name(name)
            .display_name("")
            .groups(&groups)
            .hash("hash".to_string())
            .at(10)
            .done();
        roster.add(new, &Self::sections())
    }

    fn with_eva(groups: &[&str]) -> Roster {
        let mut roster = Roster::default();
        Self::add(&mut roster, "eva", groups).unwrap();
        roster
    }

    fn groups_of(roster: &Roster, name: &str) -> Vec<String> {
        roster.set().people()[name].groups().clone()
    }
}

#[test]
fn a_gateway_that_decided_nothing_is_empty() {
    assert!(Roster::default().is_empty());
    assert!(!Office::with_eva(&[]).is_empty());
}

#[test]
fn a_name_is_taken_once_and_access_is_one_a_box_has() {
    let mut roster = Office::with_eva(&["losos-apps"]);
    let refused = |made| matches!(made, Err(Refusal::Rule(_)));
    assert!(refused(Office::add(&mut roster, "eva", &[])));
    assert!(refused(Office::add(&mut roster, "Adam", &[])));
    assert!(refused(Office::add(&mut roster, "adam", &["losos-owner"])));
    assert!(refused(Office::add(
        &mut roster,
        "adam",
        &["losos-nothing"]
    )));
    assert!(refused(Office::add(&mut roster, "adam", &["losos-role-x"])));
}

#[test]
fn the_newest_password_counts() {
    let mut roster = Office::with_eva(&[]);
    assert!(!roster.newer_password("eva", "old", 10));
    assert!(roster.newer_password("eva", "own", 5_000));
    roster.password("eva", "reset".to_string(), 20).unwrap();
    let eva = &roster.set().people()["eva"];
    assert_eq!(
        (eva.password().as_str(), eva.password_at()),
        ("reset", 5_001)
    );
    assert!(!roster.newer_password("adam", "own", 5_000));
}

#[test]
fn everyone_with_a_custom_role_moves_with_it() {
    let mut roster = Office::with_eva(&[]);
    let sections = Office::sections();
    let parts = Office::list(&["apps"]);
    let id = roster.put_role(None, "Helper", &parts, &sections).unwrap();
    assert_eq!(id, "helper");
    let role = Office::list(&["losos-role-helper"]);
    roster.access("eva", &role, &sections).unwrap();
    let both = ["losos-role-helper", "losos-apps"];
    assert_eq!(Office::groups_of(&roster, "eva"), both);
    roster
        .put_role(Some(&id), "Helper", &[], &sections)
        .unwrap();
    assert_eq!(Office::groups_of(&roster, "eva"), role);
    roster.remove_role(&id).unwrap();
    assert_eq!(Office::groups_of(&roster, "eva"), ["losos-account"]);
}

#[test]
fn a_change_to_nobody_is_refused() {
    let mut roster = Roster::default();
    let nobody = Err(Refusal::NoPerson("adam".to_string()));
    assert_eq!(roster.remove("adam"), nobody);
    assert_eq!(roster.suspend("adam", true), nobody);
    assert_eq!(roster.reset_factors("adam", 1), nobody);
}

#[test]
fn it_comes_back_from_its_file() {
    let mut roster = Office::with_eva(&["losos-apps"]);
    roster
        .put_role(None, "Helper", &[], &Office::sections())
        .unwrap();
    roster.signed("nora");
    let text = serde_json::to_string(&roster).unwrap();
    assert_eq!(serde_json::from_str::<Roster>(&text).unwrap(), roster);
    assert_eq!(vec![roster.by()], ["nora"]);
}

#[test]
fn the_page_tells_the_gateways_people_from_a_boxs_own() {
    let desk = serde_json::json!({ "sections": ["apps"], "people": [
        { "name": "eva", "displayName": "Eva", "groups": ["losos-owner"], "twoFactor": true },
        { "name": "mina", "displayName": "Mina", "groups": ["losos-apps", "losos-locked"] },
    ] });
    let docs = BTreeMap::from([("desk".to_string(), desk)]);
    let page = Office::with_eva(&[]).page(&docs);
    assert_eq!(page["people"][0]["owns"][0], "desk");
    assert_eq!(page["people"][0]["twoFactor"], true);
    assert!(page["people"][0]["password"].is_null());
    assert_eq!(page["elsewhere"][0]["name"], "mina");
    assert_eq!(page["elsewhere"].as_array().unwrap().len(), 1);
    assert_eq!(Roster::sections(&docs), ["apps".to_string()].into());
    let mina = &docs["desk"]["people"][1];
    assert_eq!(Roster::portable(mina), ["losos-apps"]);
}
