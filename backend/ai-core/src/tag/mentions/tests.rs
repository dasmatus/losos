use super::super::fixtures::Garden;
use super::*;

fn slugs(state: &State, text: &str, users: &[&str]) -> Vec<String> {
    let users: Vec<String> = users.iter().map(|user| String::from(*user)).collect();
    let reached = state.reached(text, &users);
    reached.iter().map(|one| one.slug().clone()).collect()
}

#[test]
fn mentions_reach_the_builtin_and_the_slugs() {
    let mut state = State::seeded();
    state.assistants_mut().push(Garden::gardener());
    state.assistants_mut().push(
        Garden::gardener()
            .with_enabled(false)
            .with_slug("sleepy".into()),
    );
    assert_eq!(
        slugs(&state, "ask @LosOS and @gardener please", &[]),
        ["losos-tag", "gardener"]
    );
    assert_eq!(
        slugs(&state, "", &["@tag-gardener:box.local:8448"]),
        ["gardener"]
    );
    assert_eq!(state.reached("wake @sleepy up", &[]), [] as [&Assistant; 0]);
    assert_eq!(state.reached("no handles here", &[]), [] as [&Assistant; 0]);
    // Named and typed is still once, and the named one comes first.
    let user = "@tag-gardener:box.local";
    assert_eq!(
        slugs(&state, "@losos @gardener", &[user]),
        ["gardener", "losos-tag"]
    );
}

#[test]
fn the_display_names_the_handle_too() {
    let state = State::seeded();
    assert_eq!(slugs(&state, "hey @LosOSTag", &[]), ["losos-tag"]);
    assert_eq!(slugs(&state, "hey @Tag-LosOS-tag", &[]), ["losos-tag"]);
}
