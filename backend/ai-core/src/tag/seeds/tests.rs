use super::super::skill::Skill;
use super::*;

#[test]
fn a_fresh_state_carries_the_builtin_and_the_seeds() {
    for raw in [None, Some("not json"), Some("{}")] {
        let state = State::opened(raw);
        let builtin = &state.assistants()[0];
        assert_eq!(
            (builtin.slug().as_str(), builtin.display().as_str()),
            ("losos-tag", "LosOS Tag")
        );
        assert_eq!(builtin.clearance(), State::default_clearance());
        assert!(builtin.enabled());
        assert!(state.skills().iter().all(Skill::builtin));
        assert_eq!(*state.skills(), Skill::predefined());
    }
}

#[test]
fn the_seeds_come_in_front_of_a_persons_own_skills() {
    let kept = r#"{"skills":[{"slug":"mine","display":"Mine","prompt":"p","owner":"eva"}]}"#;
    let state = State::opened(Some(kept));
    assert_eq!(state.skills().len(), Skill::predefined().len() + 1);
    assert_eq!(*state.skills()[0].slug(), "find");
    assert_eq!(*state.skills().last().unwrap().slug(), "mine");
}
