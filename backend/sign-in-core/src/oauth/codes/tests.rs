use super::{Opaque, UserCode};
use crate::counting_random::CountingRandom;

#[test]
fn values_carry_their_prefix_and_differ() {
    let random = CountingRandom::default();
    let one = Opaque::Access.fresh(&random).expect("random");
    assert!(one.starts_with("losos_at_"));
    assert_ne!(one, Opaque::Access.fresh(&random).expect("random"));
    assert_eq!(Opaque::digest(&one).len(), 64);
}

#[test]
fn user_codes_round_trip_through_what_people_type() {
    let code = UserCode::Letters
        .fresh(&CountingRandom::default())
        .expect("random");
    assert_eq!(code.len(), 8);
    let shown = UserCode::Letters.display(&code);
    assert_eq!(
        UserCode::Letters.normalize(&shown.to_lowercase()),
        Some(code)
    );
    assert_eq!(UserCode::Letters.normalize("ABCD-EFGH"), None);
    assert_eq!(UserCode::Letters.normalize("BCDF"), None);
}
