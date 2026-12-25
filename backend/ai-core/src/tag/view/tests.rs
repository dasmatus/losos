use super::super::fixtures::Garden;
use super::*;

#[test]
fn a_person_sees_their_own_and_everyones() {
    let mut state = State::seeded();
    state.assistants_mut().push(Garden::gardener());
    state.set_areas(alloc::vec![Garden::area(
        "git",
        "eva/x",
        Visibility::Private
    )]);
    let ask = Garden::ask(1, "tag-gardener", "hi");
    state.archive(ask.id().clone(), &ask, "hello");
    state.jobs_mut().push(ask);
    let count = |view: &Value, list: &str| view[list].as_array().unwrap().len();
    for (person, admin, own) in [("eva", false, 1), ("jan", false, 0), ("jan", true, 1)] {
        let view = state.view(person, admin);
        assert_eq!(count(&view, "assistants"), 1 + own, "{person}");
        for list in ["areas", "jobs", "conversations"] {
            assert_eq!(count(&view, list), own, "{person} {list}");
        }
        assert_eq!(count(&view, "skills"), 4);
    }
    let config = state.config_text("eva");
    assert!(config.contains("Gardener") && !config.contains("hello"));
    assert!(state.skills_text("eva").contains("Find where I wrote it"));
}
