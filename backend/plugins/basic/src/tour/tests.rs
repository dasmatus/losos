//! Which steps each person gets, and the page they are drawn on.

use super::facts::Feature;
use super::{Audience, Facts, Step, Tour};
use crate::view::Me;
use alloc::vec;
use serde_json::json;

fn owner() -> Me {
    Me::from_json(&json!({"name": "matus", "admin": true, "standalone": true, "sections": []}))
}

fn member() -> Me {
    Me::from_json(
        &json!({"name": "eva", "admin": false, "standalone": true, "sections": ["account"], "shared": ["chat"]}),
    )
}

#[test]
fn an_administrator_gets_the_owners_tour_and_anyone_else_the_members() {
    assert_eq!(Audience::of(&owner()), Audience::Owner);
    assert_eq!(Audience::of(&member()), Audience::Member);
    let key =
        Me::from_json(&json!({"name": null, "spareKey": true, "admin": true, "sections": []}));
    assert_eq!(Audience::of(&key), Audience::Owner);
}

#[test]
fn a_box_with_nothing_extra_has_the_six_owner_steps_and_the_two_member_steps() {
    let none = Facts::default();
    let owner = Tour::new(Audience::Owner, &none).steps;
    assert_eq!(
        owner,
        [
            Step::Overview,
            Step::Apps,
            Step::Storage,
            Step::Mesh,
            Step::History,
            Step::About
        ]
    );
    let member = Tour::new(Audience::Member, &none).steps;
    assert_eq!(member, [Step::Welcome, Step::Again]);
}

#[test]
fn a_member_never_sees_a_step_about_running_the_box() {
    use Feature::{Builder, ByName, Chat, Lend, Office, People, Profile, Repos, SignIn};
    let all = Facts {
        features: vec![
            Office, Repos, Lend, ByName, Chat, Builder, Profile, People, SignIn,
        ],
    };
    let member = Tour::new(Audience::Member, &all).steps;
    assert_eq!(
        member,
        [
            Step::Welcome,
            Step::Together,
            Step::Repos,
            Step::Chat,
            Step::Profile,
            Step::SignIn,
            Step::Again
        ]
    );
    let owner = Tour::new(Audience::Owner, &all).steps;
    assert_eq!(owner.len(), 14);
    assert!(!owner.contains(&Step::Welcome) && !owner.contains(&Step::SignIn));
}

#[test]
fn every_step_but_the_way_back_links_to_where_it_lives() {
    for step in Step::every() {
        assert_eq!(step.place().is_none(), step == Step::Again, "{step:?}");
    }
}
