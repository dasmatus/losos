use super::super::fixtures::Garden;
use super::*;

#[test]
fn a_person_grades_their_own_and_replaces_the_same_ref() {
    let mut state = State::seeded();
    let of_matus = Garden::area("git", "x/y", Visibility::Private).with_owner("matus".into());
    state.put_area("eva", false, of_matus.clone()).unwrap();
    assert_eq!(*state.areas()[0].owner(), "eva");
    state.put_area("eva", true, of_matus).unwrap();
    assert_eq!(
        (state.areas().len(), &**state.areas()[0].owner()),
        (1, "matus")
    );
}

#[test]
fn only_its_maker_edits_an_assistant_and_minted_is_kept() {
    let mut state = State::seeded();
    state
        .put_assistant("eva", false, Garden::gardener())
        .unwrap();
    state.assistants_mut()[1].set_minted(true);
    let refused = state.put_assistant("jan", true, Garden::gardener());
    assert_eq!(refused, Err("not jan's assistant: gardener".into()));
    state
        .put_assistant("eva", false, Garden::gardener())
        .unwrap();
    assert!(state.assistants()[1].minted());
    let builtin = state.assistants()[0].clone();
    assert!(state.put_assistant("eva", false, builtin.clone()).is_err());
    assert!(state.put_assistant("eva", true, builtin).is_ok());
}

#[test]
fn a_seeded_skill_is_an_administrators() {
    let mut state = State::seeded();
    let find = state.skills()[0].clone();
    assert!(state.put_skill("eva", false, find.clone()).is_err());
    assert!(state.drop_skill("eva", false, "find").is_err());
    assert!(state.put_skill("eva", true, find).is_ok());
    assert!(state.drop_skill("eva", true, "find").is_ok());
    assert_eq!(
        state.drop_skill("eva", true, "find"),
        Err("no such skill: find".into())
    );
}

#[test]
fn conversations_are_capped_newest_first() {
    let mut state = State::seeded();
    let ask = Garden::ask(1, "tag-losos-tag", "hi");
    for number in 0..=Limit::Conversations.count() {
        state.archive(number.to_string(), &ask, "hello");
    }
    assert_eq!(state.conversations().len(), Limit::Conversations.count());
    assert_eq!(*state.conversations()[0].id(), "512");
}
