use super::*;
use crate::tag::State;

fn skill(owner: &str, display: &str) -> Skill {
    Skill::build()
        .slug("notes".into())
        .display(display.into())
        .prompt("Answer from the notes.".into())
        .owner(owner.into())
        .builtin(false)
        .done()
}

#[test]
fn an_administrator_changes_and_removes_everyones_skill() {
    let mut state = State::seeded();
    let everyone = TagName::Everyone.text();
    state
        .put_skill("ada", true, skill(everyone, "Notes"))
        .unwrap();
    assert!(state.put_skill("eva", false, skill("eva", "Mine")).is_err());
    assert!(state.drop_skill("eva", false, "notes").is_err());
    state
        .put_skill("bob", true, skill(everyone, "All notes"))
        .unwrap();
    assert!(state
        .skills()
        .iter()
        .any(|kept| *kept.display() == "All notes"));
    state.drop_skill("ada", true, "notes").unwrap();
    assert!(state.skills().iter().all(|kept| *kept.slug() != "notes"));
}

#[test]
fn a_persons_skill_stays_their_own() {
    let mut state = State::seeded();
    state
        .put_skill("eva", false, skill("eva", "Notes"))
        .unwrap();
    assert!(state.put_skill("ada", true, skill("ada", "Taken")).is_err());
    assert!(state.drop_skill("ada", true, "notes").is_err());
    state.drop_skill("eva", false, "notes").unwrap();
}
