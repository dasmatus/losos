use super::*;

#[test]
fn a_wrong_token_may_be_tried_again_and_a_bad_name_may_not() {
    let wrong = Refusal::from(Refused::BadCredentials);
    assert_eq!(wrong.status(), 401);
    assert_eq!(*wrong.message(), "The token is not one this box made.");
    let named = Refusal::from(Refused::BadName("the name is empty".into()));
    assert_eq!(
        (named.status(), &**named.message()),
        (403, "the name is empty")
    );
}
