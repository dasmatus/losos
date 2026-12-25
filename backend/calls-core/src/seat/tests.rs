use super::*;

#[test]
fn media_stays_in_its_call_and_never_comes_back() {
    let seat = |pid, call: &str| Seat {
        pid,
        call: CallId::new(call.into()),
    };
    let (eva, jan, other) = (seat(1, "a"), seat(2, "a"), seat(3, "b"));
    assert!(eva.hears(&jan) && jan.hears(&eva));
    assert!(!eva.hears(&eva));
    assert!(!eva.hears(&other) && !other.hears(&eva));
}
