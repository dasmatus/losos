use super::Lifetime;

#[test]
fn remembering_stretches_both_limits() {
    assert_eq!(Lifetime::idle(false), 7_200);
    assert_eq!(Lifetime::absolute(false), 43_200);
    assert_eq!(Lifetime::idle(true), Lifetime::absolute(true));
    assert!(Lifetime::idle(true) > Lifetime::absolute(false));
}
