use super::super::fixtures::Garden;
use super::*;

fn reads(state: &State, clearance: Visibility, kind: &str, reference: &str) -> bool {
    State::allowed(clearance, state.area_of(kind, reference))
}

#[test]
fn ranks_order_the_conversation() {
    let mut state = State::seeded();
    state.areas = alloc::vec![Garden::area("git", "eva/wallet", Visibility::Private)];
    // An internal reader stays out of the private repo, a reader at
    // private clearance reads it, a public one reads no more than public.
    assert!(!reads(&state, Visibility::Internal, "git", "eva/wallet"));
    assert!(reads(&state, Visibility::Private, "git", "eva/wallet"));
    assert!(!reads(&state, Visibility::Public, "git", "eva/wallet"));
    // Anything no area grades is always open.
    assert!(reads(&state, Visibility::Public, "git", "eva/garden"));
    assert!(State::allowed(Visibility::Public, None));
    // Files under the graded folder grade with it.
    let folder = Garden::area("cloud", "Documents", Visibility::Internal);
    state.areas.push(folder);
    assert!(state.area_of("cloud", "Documents/plan.md").is_some());
    assert!(state.area_of("cloud", "Documents2/plan.md").is_none());
    assert!(reads(
        &state,
        Visibility::Internal,
        "cloud",
        "Documents/plan.md"
    ));
    assert!(!reads(
        &state,
        Visibility::Public,
        "cloud",
        "Documents/plan.md"
    ));
}

#[test]
fn visibility_has_exactly_three_fixed_values_in_gits_order() {
    let ranks = Visibility::all().map(|one| (one.as_str(), one.rank()));
    assert_eq!(ranks, [("private", 0), ("internal", 1), ("public", 2)]);
    for one in Visibility::all() {
        assert_eq!(Visibility::parse(one.as_str()), Some(one));
    }
    // Unknown values, including old level names, are refused.
    for unknown in ["everyday", "secret", "mystery", "Private", ""] {
        assert_eq!(Visibility::parse(unknown), None);
    }
}
