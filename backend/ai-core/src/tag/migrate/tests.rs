use super::*;

#[test]
fn an_old_everyday_state_still_loads_migrated() {
    // Custom levels, one of them on an area and one as a clearance, and
    // no colour or icon.
    let raw = r#"{
            "levels": [
                {"name":"everyday","description":"everything on this box"},
                {"name":"secret"}
            ],
            "areas": [{"kind":"git","owner":"eva","ref":"eva/wallet","level":"everyday"}],
            "assistants": [{"slug":"gardener","display":"Gardener","clearance":"secret","owner":"eva"}],
            "clearances": {"eva":"everyday"},
            "skills": []
        }"#;
    let state = State::migrated(raw).expect("old state loads");
    assert_eq!(state.areas()[0].level(), State::default_clearance());
    let gardener = state
        .assistants()
        .iter()
        .find(|known| *known.slug() == "gardener")
        .unwrap();
    // An unknown old level reads as private, the safe side.
    assert_eq!(gardener.clearance(), Visibility::Private);
    assert_eq!(*gardener.color(), "");
    assert_eq!(*gardener.icon(), "");
    assert_eq!(
        state.clearances().get("eva"),
        Some(&State::default_clearance())
    );
}

#[test]
fn a_state_in_the_new_shape_loads_unchanged() {
    let raw = r#"{"areas":[{"kind":"git","owner":"eva","ref":"x","level":"private"}],"clearances":{"eva":"public"}}"#;
    let state = State::migrated(raw).unwrap();
    assert_eq!(state.areas()[0].level(), Visibility::Private);
    assert_eq!(state.clearances().get("eva"), Some(&Visibility::Public));
    assert_eq!(State::migrated("7"), None);
}
