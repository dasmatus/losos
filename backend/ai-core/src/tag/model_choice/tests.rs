use super::super::fixtures::Garden;
use super::*;

fn with_model(model: &str) -> Assistant {
    Garden::gardener().with_model(model.into())
}

/// Holds `gemma3:1b` and nothing else.
fn holds(model: &str) -> Option<bool> {
    (!model.is_empty()).then_some(model == "gemma3:1b")
}

#[test]
fn a_person_cannot_have_the_box_download_a_model() {
    let state = State::seeded();
    let next = with_model("llama3:70b");
    let refused = state.model_allowed(false, &next, holds).unwrap_err();
    assert!(refused.contains("Only an administrator"), "{refused}");
    assert!(state.model_allowed(true, &next, holds).is_ok());
}

#[test]
fn a_person_picks_the_default_or_a_model_the_box_holds() {
    for model in ["", "  ", "gemma3:1b"] {
        let next = with_model(model);
        assert!(State::seeded().model_allowed(false, &next, holds).is_ok());
    }
}

#[test]
fn a_person_still_edits_an_assistant_whose_model_an_administrator_chose() {
    let mut state = State::seeded();
    state
        .put_assistant("eva", true, with_model("llama3:70b"))
        .unwrap();
    let next = with_model("llama3:70b");
    assert!(state.model_allowed(false, &next, |_| None).is_ok());
    let other = with_model("llama3:8b");
    assert!(state.model_allowed(false, &other, holds).is_err());
}

#[test]
fn a_box_that_cannot_tell_refuses() {
    let next = with_model("gemma3:1b");
    let refused = State::seeded()
        .model_allowed(false, &next, |_| None)
        .unwrap_err();
    assert!(refused.contains("could not check"), "{refused}");
}
